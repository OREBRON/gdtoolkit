//! Feature flags, evaluated through OpenFeature.
//!
//! Swap the provider in [`load`] to read them from flagd, OFREP, etc.

use std::borrow::Cow;

use anyhow::{Context, Result, anyhow};
use open_feature::{Client, EvaluationErrorCode, EvaluationResult, OpenFeature};
use open_feature_env_var::EnvVarProvider;

use crate::{
    config::Config,
    limits::Limits,
    metric::{Metric, Scores},
};

pub struct Flags {
    pub limits: Limits,
    pub shader_analysis: bool,
}

/// Unset flags fall back to the project's settings.
pub async fn load(config: &Config) -> Result<Flags> {
    let client = client().await;
    let mut limits = Scores::new();
    for metric in Metric::ALL {
        limits.insert(metric, limit(&client, metric, config.limit(metric)).await?);
    }
    Ok(Flags {
        limits: Limits::new(limits),
        shader_analysis: shader_analysis(&client).await?,
    })
}

async fn client() -> Client {
    let mut api = OpenFeature::singleton_mut().await;
    api.set_provider(EnvVarProvider::new(env_name)).await;
    api.create_client()
}

/// `cognitive-threshold` -> `GDTOOLKIT_COGNITIVE_THRESHOLD`
fn env_name(key: &str) -> Cow<'_, str> {
    format!("GDTOOLKIT_{}", key.replace('-', "_").to_uppercase()).into()
}

async fn limit(client: &Client, metric: Metric, default: u32) -> Result<u32> {
    let key = &format!("{}-threshold", metric.name());
    let value = or_default(
        key,
        client.get_int_value(key, None, None).await,
        default.into(),
    )?;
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
