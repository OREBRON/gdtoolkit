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
    config::Config,
    exclude::Excludes,
    files::{self, Filter},
    flags,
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
    let config = Config::find(&cli.paths[0])?;
    let flags = flags::load(&config).await?;
    let limits = cli.limits(&flags);
    let mut excludes = Excludes::default();
    excludes.add(&files::canonical(Path::new("."))?, &cli.exclude)?;
    excludes.add(&config.folder, &config.exclude)?;
    let filter = Filter {
        shaders: flags.shader_analysis,
        addons: cli.include_addons || config.include_addons,
        excludes,
    };
    let found = files::discover(&cli.paths, &filter)?;
    let analyses = found
        .files
        .into_iter()
        .map(|(path, language)| Ok((analysis::analyze_file(&path, language)?, path)))
        .collect::<Result<Vec<_>>>()?;
    if let Some(file) = &cli.write_baseline {
        return write_baseline(file, &analyses, &limits);
    }
    let mut report = check(&cli, &analyses, limits)?;
    report.summary.skipped_addons = found.skipped_addons;
    report.summary.excluded = found.excluded;
    print!("{}", report.render(cli.format)?);
    Ok(report.passed)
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

fn check(cli: &Cli, analyses: &[(Analysis, PathBuf)], limits: Limits) -> Result<Report> {
    let baseline = cli.baseline.as_deref().map(Baseline::load).transpose()?;
    let mut report = Report::new(limits, cli.all);
    for (analysis, path) in analyses {
        let known = baseline.as_ref().map(|b| b.known(path)).transpose()?;
        report.add(path, analysis, &known.unwrap_or_default());
    }
    report.rank(cli.shown());
    Ok(report)
}
