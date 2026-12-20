use std::path::Path;

use anyhow::{Context, Result};
use ignore::gitignore::{Gitignore, GitignoreBuilder};

/// Patterns for files to leave out, written like the lines of a `.gitignore`.
#[derive(Default)]
pub struct Excludes(Vec<Gitignore>);

impl Excludes {
    /// Adds patterns that are relative to `folder`.
    pub fn add(&mut self, folder: &Path, patterns: &[String]) -> Result<()> {
        let mut builder = GitignoreBuilder::new(folder);
        for pattern in patterns {
            builder
                .add_line(None, pattern)
                .with_context(|| format!("invalid exclude pattern `{pattern}`"))?;
        }
        self.0.push(builder.build()?);
        Ok(())
    }

    /// Whether `inside`, a file below `root`, or one of the folders between them is excluded.
    /// `root` itself is never tested, so a path given by the user is always checked.
    pub fn contain(&self, root: &Path, inside: &Path) -> bool {
        inside
            .ancestors()
            .filter(|part| !part.as_os_str().is_empty())
            .any(|part| self.matches(&root.join(part), part != inside))
    }

    fn matches(&self, path: &Path, is_folder: bool) -> bool {
        self.0
            .iter()
            .any(|patterns| patterns.matched(path, is_folder).is_ignore())
    }
}
