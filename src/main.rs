use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;
use godot_toolkit::{analysis, cli::Cli, files, flags, report::Report};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(2)
        }
    }
}

/// Returns whether every function is within the limits.
async fn run(cli: Cli) -> Result<bool> {
    let flags = flags::load().await?;
    let mut report = Report::new(cli.limits(&flags), cli.all);
    for (path, language) in files::discover(&cli.paths, flags.shader_analysis)? {
        report.add(&path, &analysis::analyze_file(&path, language)?);
    }
    print!("{report}");
    Ok(report.passed())
}
