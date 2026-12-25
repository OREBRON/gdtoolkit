use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::Result;
use clap::Parser;
use gdtoolkit::{
    analysis::{Analysis, analyze_file},
    base::Base,
    baseline::Baseline,
    cli::{Cli, GUIDE},
    files,
    hook::{self, Command},
    language::Language,
    limits::Limits,
    report::Report,
    setup::Setup,
};

type Files = [(PathBuf, Language)];
type Analyses = [(Analysis, PathBuf)];

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(message) => return print_message(&message),
    };
    match run(cli).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("error: {error:#}");
            hook::failure()
        }
    }
}

/// Prints what clap has to say: wrong arguments, `--help` or `--version`.
fn print_message(message: &clap::Error) -> ExitCode {
    let _ = message.print();
    match message.exit_code() {
        0 => ExitCode::SUCCESS,
        _ => hook::failure(),
    }
}

/// Returns whether everything is within the limits.
async fn run(cli: Cli) -> Result<bool> {
    if let Some(Command::Hook(hook)) = &cli.command {
        return hook.execute().await.map(|()| true);
    }
    if cli.help_llm {
        print!("{GUIDE}");
        return Ok(true);
    }
    let Setup { limits, filter } = Setup::load(&cli).await?;
    let found = files::discover(&cli.paths, &filter)?;
    if let Some(file) = &cli.write_baseline {
        return write_baseline(&cli, file, &analyze(&found.files)?, limits);
    }
    let mut report = match &cli.base {
        Some(base) => check_changes(&cli, base, &found.files, limits)?,
        None => check_all(&cli, &found.files, limits)?,
    };
    report.summary.skipped_addons = found.skipped_addons;
    report.summary.excluded = found.excluded;
    report.rank(cli.shown());
    print!("{}", report.render(cli.format)?);
    Ok(report.passed)
}

/// Returns whether the baseline covers everything over a limit.
fn write_baseline(cli: &Cli, file: &Path, analyses: &Analyses, limits: Limits) -> Result<bool> {
    let baseline = Baseline::updated(file, analyses, &limits)?;
    let report = check(Report::new(limits, cli.all), analyses, Some(&baseline))?;
    baseline.save(file)?;
    let (recorded, file) = (baseline.len(), file.display());
    println!("{recorded} violations recorded in {file}");
    if !report.passed {
        let refused = report.summary.failed;
        println!("{refused} new or worse, not added; use --baseline {file} to list them");
    }
    Ok(report.passed)
}

fn analyze(files: &Files) -> Result<Vec<(Analysis, PathBuf)>> {
    files
        .iter()
        .map(|(path, language)| Ok((analyze_file(path, *language)?, path.clone())))
        .collect()
}

/// Looks only at the files that are not the same as in the revision `base`.
fn check_changes(cli: &Cli, base: &str, files: &Files, limits: Limits) -> Result<Report> {
    let mut base = Base::open(&cli.paths[0], base)?;
    let mut report = Report::of_changes(limits, cli.all);
    report.explain = cli.explain;
    for (path, language) in files {
        match base.old(path, *language)? {
            Some(old) => report.add_changed(path, &analyze_file(path, *language)?, &old),
            None => report.skip_unchanged(),
        }
    }
    Ok(report)
}

fn check_all(cli: &Cli, files: &Files, limits: Limits) -> Result<Report> {
    let analyses = analyze(files)?;
    let baseline = cli.baseline.as_deref().map(Baseline::load).transpose()?;
    let mut report = Report::new(limits, cli.all);
    report.explain = cli.explain;
    check(report, &analyses, baseline.as_ref())
}

fn check(mut report: Report, analyses: &Analyses, baseline: Option<&Baseline>) -> Result<Report> {
    for (analysis, path) in analyses {
        let known = baseline.map(|b| b.known(path)).transpose()?;
        report.add(path, analysis, &known.unwrap_or_default());
    }
    Ok(report)
}
