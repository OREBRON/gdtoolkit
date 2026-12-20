use std::path::{Path, PathBuf};

use anyhow::Result;
use ignore::Walk;

use crate::language::Language;

pub struct Filter {
    pub shaders: bool,
    pub addons: bool,
}

#[derive(Default)]
pub struct Found {
    pub files: Vec<(PathBuf, Language)>,
    /// Supported files left out because they are in an `addons` folder
    pub skipped_addons: usize,
}

/// Finds the supported files under `roots`, honoring `.gitignore` and skipping hidden folders.
pub fn discover(roots: &[PathBuf], filter: &Filter) -> Result<Found> {
    let mut found = Found::default();
    for root in roots {
        for entry in Walk::new(root) {
            found.add(entry?.path(), root, filter);
        }
    }
    found.files.sort_by(|a, b| a.0.cmp(&b.0));
    found.files.dedup();
    Ok(found)
}

impl Found {
    fn add(&mut self, path: &Path, root: &Path, filter: &Filter) {
        let Some(language) = supported(path, filter.shaders) else {
            return;
        };
        if filter.addons || !is_addon(path, root) {
            self.files.push((tidy(path), language));
        } else {
            self.skipped_addons += 1;
        }
    }
}

/// Folders above `root` do not count, so an addon can still be checked by passing its path.
fn is_addon(path: &Path, root: &Path) -> bool {
    let inside = path.strip_prefix(root).unwrap_or(path);
    inside.iter().any(|part| part == "addons")
}

/// `./a.gd` -> `a.gd`
fn tidy(path: &Path) -> PathBuf {
    path.strip_prefix(".").unwrap_or(path).to_path_buf()
}

fn supported(path: &Path, shaders: bool) -> Option<Language> {
    Language::from_path(path)
        .filter(|language| shaders || *language != Language::Shader)
        .filter(|_| path.is_file())
}
