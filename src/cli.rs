use std::path::PathBuf;

use clap::Parser;

use crate::{flags::Flags, hook::Command, limits::Limits, metric::Metric, render::Format};

const DETAILS: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCompany: OREBRON\nAuthor: ",
    env!("CARGO_PKG_AUTHORS"),
);

const AFTER_HELP: &str = "\
LLM agents: run with --help-llm for the full guide.
Automatic check for Claude Code and Codex: see `gdtoolkit hook --help`.";

/// Printed by `--help-llm`
pub const GUIDE: &str = include_str!("guide.md");

const DEFAULT_SHOWN: usize = 50;

/// Each explained finding takes many lines.
const DEFAULT_EXPLAINED: usize = 10;

/// Measure the complexity and size of GDScript and Godot shader code.
#[derive(Parser)]
#[command(version, long_version = DETAILS)]
#[command(after_help = AFTER_HELP)]
// `hook` is only a command as the first argument, and `help` stays a path like any other.
#[command(args_conflicts_with_subcommands = true, disable_help_subcommand = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Files or directories to analyze
    #[arg(default_value = ".")]
    pub paths: Vec<PathBuf>,

    /// Highest allowed cognitive complexity (overrides the feature flag)
    #[arg(long)]
    max_cognitive: Option<u32>,

    /// Highest allowed cyclomatic complexity (overrides the feature flag)
    #[arg(long)]
    max_cyclomatic: Option<u32>,

    /// Most lines of code allowed in a function (overrides the feature flag)
    #[arg(long)]
    max_function_lines: Option<u32>,

    /// Most parameters allowed in a function (overrides the feature flag)
    #[arg(long)]
    max_parameters: Option<u32>,

    /// Deepest nesting allowed in a function (overrides the feature flag)
    #[arg(long)]
    max_nesting: Option<u32>,

    /// Most lines of code allowed in a file (overrides the feature flag)
    #[arg(long)]
    max_file_lines: Option<u32>,

    /// Leave out files matching PATTERN, written as in .gitignore; can be repeated
    #[arg(long, value_name = "PATTERN")]
    pub exclude: Vec<String>,

    /// Also check third-party code in `addons` folders
    #[arg(long)]
    pub include_addons: bool,

    /// List every file and function, not only those over a limit
    #[arg(long)]
    pub all: bool,

    /// Show which lines the cognitive, cyclomatic and nesting scores of each finding come from
    #[arg(long, conflicts_with = "write_baseline")]
    pub explain: bool,

    /// How many findings to show, worst first; 0 for no limit
    /// [default: 50, 0 with --all, 10 with --explain]
    #[arg(long, value_name = "N")]
    limit: Option<usize>,

    /// How to print the report
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub format: Format,

    /// Check only what changed since the git revision REF; fail only on what is new or worse
    #[arg(long, value_name = "REF", conflicts_with_all = ["baseline", "write_baseline"])]
    pub base: Option<String>,

    /// Fail only on files and functions that are new or worse than in FILE
    #[arg(long, value_name = "FILE")]
    pub baseline: Option<PathBuf>,

    /// Record the files and functions over a limit in FILE instead of failing on them;
    /// an existing FILE only gets stricter: scores go down, nothing is added
    #[arg(long, value_name = "FILE", conflicts_with_all = ["baseline", "format"])]
    pub write_baseline: Option<PathBuf>,

    /// Print a guide for LLM agents: output, metrics, workflow and rules
    #[arg(long)]
    pub help_llm: bool,
}

impl Cli {
    /// The most findings to show, if there is a limit.
    pub fn shown(&self) -> Option<usize> {
        let default = match (self.all, self.explain) {
            (true, _) => 0,
            (_, true) => DEFAULT_EXPLAINED,
            _ => DEFAULT_SHOWN,
        };
        Some(self.limit.unwrap_or(default)).filter(|&limit| limit > 0)
    }

    /// Command line first, then feature flags.
    pub fn limits(&self, flags: &Flags) -> Limits {
        let chosen = [
            (Metric::Cognitive, self.max_cognitive),
            (Metric::Cyclomatic, self.max_cyclomatic),
            (Metric::FunctionLines, self.max_function_lines),
            (Metric::Parameters, self.max_parameters),
            (Metric::Nesting, self.max_nesting),
            (Metric::FileLines, self.max_file_lines),
        ];
        let limit = |(metric, value): (Metric, Option<u32>)| {
            (metric, value.unwrap_or(flags.limits.get(metric)))
        };
        Limits::new(chosen.into_iter().map(limit).collect())
    }
}
