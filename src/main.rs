use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::Result;
use clap::Parser;
use gdtoolkit::{
    analysis::{self, Analysis},
    baseline::Baseline,
    cli::Cli,
    files, flags,
    limits::Limits,
    report::Report,
};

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

/// Returns whether everything is within the limits.
async fn run(cli: Cli) -> Result<bool> {
    let flags = flags::load().await?;
    let limits = cli.limits(&flags);
    let analyses = files::discover(&cli.paths, flags.shader_analysis)?
        .into_iter()
        .map(|(path, language)| Ok((analysis::analyze_file(&path, language)?, path)))
        .collect::<Result<Vec<_>>>()?;
    match &cli.write_baseline {
        Some(file) => write_baseline(file, &analyses, &limits),
        None => check(&cli, &analyses, limits),
    }
}

fn write_baseline(file: &Path, analyses: &[(Analysis, PathBuf)], limits: &Limits) -> Result<bool> {
    let mut baseline = Baseline::new(file)?;
    for (analysis, path) in analyses {
        baseline.record(path, analysis, limits)?;
    }
    baseline.save(file)?;
    println!(
        "{} violations recorded in {}",
        baseline.len(),
        file.display()
    );
    Ok(true)
}

fn check(cli: &Cli, analyses: &[(Analysis, PathBuf)], limits: Limits) -> Result<bool> {
    let baseline = cli.baseline.as_deref().map(Baseline::load).transpose()?;
    let mut report = Report::new(limits, cli.all);
    for (analysis, path) in analyses {
        let known = baseline.as_ref().map(|b| b.known(path)).transpose()?;
        report.add(path, analysis, &known.unwrap_or_default());
    }
    report.rank(cli.shown());
    print!("{}", report.render(cli.format)?);
    Ok(report.passed)
}
