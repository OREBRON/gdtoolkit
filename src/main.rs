use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::Result;
use clap::Parser;
use gdtoolkit::{
    analysis::{self, Analysis},
    baseline::Baseline,
    cli::{Cli, GUIDE},
    config::Config,
    exclude::Excludes,
    files::{self, Filter},
    flags,
    limits::Limits,
    report::Report,
};

type Analyses = [(Analysis, PathBuf)];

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
    if cli.help_llm {
        print!("{GUIDE}");
        return Ok(true);
    }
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
        return write_baseline(&cli, file, &analyses, limits);
    }
    let baseline = cli.baseline.as_deref().map(Baseline::load).transpose()?;
    let mut report = check(&cli, &analyses, limits, baseline.as_ref())?;
    report.summary.skipped_addons = found.skipped_addons;
    report.summary.excluded = found.excluded;
    print!("{}", report.render(cli.format)?);
    Ok(report.passed)
}

/// Returns whether the baseline covers everything over a limit.
fn write_baseline(cli: &Cli, file: &Path, analyses: &Analyses, limits: Limits) -> Result<bool> {
    let baseline = updated_baseline(file, analyses, &limits)?;
    let report = check(cli, analyses, limits, Some(&baseline))?;
    baseline.save(file)?;
    let (recorded, file) = (baseline.len(), file.display());
    println!("{recorded} violations recorded in {file}");
    if !report.passed {
        let refused = report.summary.failed;
        println!("{refused} new or worse, not added; use --baseline {file} to list them");
    }
    Ok(report.passed)
}

/// An existing baseline can only get stricter.
fn updated_baseline(file: &Path, analyses: &Analyses, limits: &Limits) -> Result<Baseline> {
    if !file.exists() {
        let mut baseline = Baseline::new(file)?;
        for (analysis, path) in analyses {
            baseline.record(path, analysis, limits)?;
        }
        return Ok(baseline);
    }
    let mut baseline = Baseline::load(file)?;
    for (analysis, path) in analyses {
        baseline.tighten(path, analysis, limits)?;
    }
    baseline.forget_deleted();
    Ok(baseline)
}

fn check(
    cli: &Cli,
    analyses: &Analyses,
    limits: Limits,
    baseline: Option<&Baseline>,
) -> Result<Report> {
    let mut report = Report::new(limits, cli.all);
    for (analysis, path) in analyses {
        let known = baseline.map(|b| b.known(path)).transpose()?;
        report.add(path, analysis, &known.unwrap_or_default());
    }
    report.rank(cli.shown());
    Ok(report)
}
