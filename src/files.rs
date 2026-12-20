use std::path::{Path, PathBuf};

use anyhow::Result;
use ignore::Walk;

use crate::language::Language;

/// Finds the supported files under `roots`, honoring `.gitignore` and skipping hidden folders.
pub fn discover(roots: &[PathBuf], shaders: bool) -> Result<Vec<(PathBuf, Language)>> {
    let mut found = Vec::new();
    for entry in roots.iter().flat_map(Walk::new) {
        let path = entry?.into_path();
        if let Some(language) = supported(&path, shaders) {
            found.push((tidy(&path), language));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.dedup();
    Ok(found)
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
