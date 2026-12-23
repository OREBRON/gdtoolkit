//! Finds the repository and the commit to compare with.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

use crate::{
    files::canonical,
    git::{self, Git, complaint},
};

/// The top folder of the repository around `path`
pub fn root(git: &Git, path: &Path) -> Result<PathBuf> {
    let output = git.run(&["rev-parse", "--show-toplevel"])?;
    ensure!(
        output.status.success(),
        "{} is not in a git repository, which --base needs; \
         check a path in a repository or leave out --base ({})",
        path.display(),
        complaint(&output)
    );
    let folder = output.stdout.strip_suffix(b"\n").unwrap_or(&output.stdout);
    canonical(&git::path(folder))
}

/// The last commit that HEAD has in common with `reference`
pub fn merge_base(git: &Git, reference: &str) -> Result<String> {
    let commit = resolve(git, reference)?;
    let output = git.run(&["merge-base", &commit, "HEAD"])?;
    match output.status.code() {
        Some(0) => id(&output.stdout),
        Some(1) => bail!(
            "HEAD has no common commit with `{reference}`; in a shallow clone, fetch the whole \
             history first: `git fetch --unshallow`, or `fetch-depth: 0` in a CI checkout"
        ),
        _ => bail!("git merge-base failed: {}", complaint(&output)),
    }
}

fn resolve(git: &Git, reference: &str) -> Result<String> {
    // Git would read these as an option or as "not this commit".
    let is_name = !reference.starts_with(['-', '^']);
    let commit = if is_name { find(git, reference)? } else { None };
    let commit = commit.with_context(|| {
        format!(
            "the git revision `{reference}` does not exist; check the name (in CI a branch may \
             only be there as `origin/NAME`) or fetch it first (a shallow clone needs the whole \
             history: `fetch-depth: 0`)"
        )
    })?;
    refuse_ambiguous(git, reference, &commit)?;
    Ok(commit)
}

/// Git silently picks one of several refs with the same short name. A new branch or tag called
/// `origin/main` would then be compared with instead of the remote branch.
fn refuse_ambiguous(git: &Git, reference: &str, commit: &str) -> Result<()> {
    for kind in ["refs", "refs/tags", "refs/heads", "refs/remotes"] {
        let other = find(git, &format!("{kind}/{reference}"))?;
        ensure!(
            other.is_none_or(|other| other == commit),
            "`{reference}` is ambiguous: `{kind}/{reference}` is another commit than the one git \
             picks; use the full name, such as `refs/heads/{reference}`, `refs/tags/{reference}` \
             or `refs/remotes/{reference}`"
        );
    }
    Ok(())
}

/// The commit that `name` stands for, if there is one
fn find(git: &Git, name: &str) -> Result<Option<String>> {
    let commit = format!("{name}^{{commit}}");
    let output = git.run(&["rev-parse", "--verify", "--quiet", &commit])?;
    let is_found = output.status.success();
    is_found.then(|| id(&output.stdout)).transpose()
}

fn id(output: &[u8]) -> Result<String> {
    let id = str::from_utf8(output)?.trim();
    let is_id = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit());
    ensure!(is_id, "git printed `{id}` instead of a commit");
    Ok(id.to_owned())
}
