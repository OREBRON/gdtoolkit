use std::path::PathBuf;

use clap::Parser;

use crate::{flags::Flags, limits::Limits};

/// Measure the complexity of GDScript and Godot shader functions.
#[derive(Parser)]
#[command(version)]
pub struct Cli {
    /// Files or directories to analyze
    #[arg(default_value = ".")]
    pub paths: Vec<PathBuf>,

    /// Highest allowed cognitive complexity (overrides the feature flag)
    #[arg(long)]
    max_cognitive: Option<u32>,

    /// Highest allowed cyclomatic complexity (overrides the feature flag)
    #[arg(long)]
    max_cyclomatic: Option<u32>,

    /// List every function, not only those over a limit
    #[arg(long)]
    pub all: bool,

    /// Fail only on functions that are new or worse than in FILE
    #[arg(long, value_name = "FILE")]
    pub baseline: Option<PathBuf>,

    /// Record the functions over a limit in FILE instead of failing on them
    #[arg(long, value_name = "FILE", conflicts_with = "baseline")]
    pub write_baseline: Option<PathBuf>,
}

impl Cli {
    /// Command line first, then feature flags.
    pub fn limits(&self, flags: &Flags) -> Limits {
        Limits {
            cognitive: self.max_cognitive.unwrap_or(flags.cognitive_threshold),
            cyclomatic: self.max_cyclomatic.unwrap_or(flags.cyclomatic_threshold),
        }
    }
}
