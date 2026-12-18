//! Feature flags, evaluated through OpenFeature.
//!
//! Swap the provider in [`load`] to read them from flagd, OFREP, etc.

use std::borrow::Cow;

use anyhow::{Context, Result, anyhow};
use open_feature::{Client, EvaluationErrorCode, EvaluationResult, OpenFeature};
use open_feature_env_var::EnvVarProvider;

const COGNITIVE_THRESHOLD: i64 = 15;
const CYCLOMATIC_THRESHOLD: i64 = 10;

pub struct Flags {
    pub cognitive_threshold: u32,
    pub cyclomatic_threshold: u32,
    pub shader_analysis: bool,
}

pub async fn load() -> Result<Flags> {
    let client = client().await;
    Ok(Flags {
        cognitive_threshold: threshold(&client, "cognitive-threshold", COGNITIVE_THRESHOLD).await?,
        cyclomatic_threshold: threshold(&client, "cyclomatic-threshold", CYCLOMATIC_THRESHOLD)
            .await?,
        shader_analysis: shader_analysis(&client).await?,
    })
}

async fn client() -> Client {
    let mut api = OpenFeature::singleton_mut().await;
    api.set_provider(EnvVarProvider::new(env_name)).await;
    api.create_client()
}

/// `cognitive-threshold` -> `GODOT_TOOLKIT_COGNITIVE_THRESHOLD`
fn env_name(key: &str) -> Cow<'_, str> {
    format!("GODOT_TOOLKIT_{}", key.replace('-', "_").to_uppercase()).into()
}

async fn threshold(client: &Client, key: &str, default: i64) -> Result<u32> {
    let value = or_default(key, client.get_int_value(key, None, None).await, default)?;
    u32::try_from(value).with_context(|| format!("flag `{key}` is out of range: {value}"))
}

async fn shader_analysis(client: &Client) -> Result<bool> {
    let key = "shader-analysis";
    or_default(key, client.get_bool_value(key, None, None).await, true)
}

/// An unset flag means the default; a malformed one is an error, not a silent default.
fn or_default<T>(key: &str, result: EvaluationResult<T>, default: T) -> Result<T> {
    match result {
        Ok(value) => Ok(value),
        Err(error) if error.code == EvaluationErrorCode::FlagNotFound => Ok(default),
        Err(error) => Err(anyhow!("flag `{key}` ({}): {error:?}", env_name(key))),
    }
}
