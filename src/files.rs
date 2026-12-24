use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ignore::WalkBuilder;

use crate::{exclude::Excludes, language::Language};

pub struct Filter {
    pub shaders: bool,
    pub addons: bool,
    pub excludes: Excludes,
}

#[derive(Default)]
pub struct Found {
    pub files: Vec<(PathBuf, Language)>,
    /// Supported files left out because they are in an `addons` folder
    pub skipped_addons: usize,
    /// Supported files left out by a pattern
    pub excluded: usize,
}

/// Finds the supported files under `roots`, honoring `.gitignore` and skipping hidden folders.
pub fn discover(roots: &[PathBuf], filter: &Filter) -> Result<Found> {
    let mut found = Found::default();
    for root in roots {
        let real_root = canonical(root)?;
        // Also honor `.gitignore` in projects that are not git repositories
        let walk = WalkBuilder::new(root)
            .require_git(is_below_other_rules(&real_root))
            .build();
        for entry in walk {
            let path = entry?.into_path();
            let inside = path.strip_prefix(root).unwrap_or(&path);
            found.add(&path, &real_root, inside, filter);
        }
    }
    found.files.sort_by(|a, b| a.0.cmp(&b.0));
    found.files.dedup();
    Ok(found)
}

impl Found {
    /// `inside` is the part of `path` below the root. Folders above it do not count, so an
    /// addon or an excluded folder can still be checked by passing its path.
    fn add(&mut self, path: &Path, root: &Path, inside: &Path, filter: &Filter) {
        let Some(language) = supported(path, filter.shaders) else {
            return;
        };
        if filter.excludes.contain(root, inside) {
            self.excluded += 1;
        } else if !filter.addons && inside.iter().any(|part| part == "addons") {
            self.skipped_addons += 1;
        } else {
            self.files.push((tidy(path), language));
        }
    }
}

pub fn canonical(path: &Path) -> Result<PathBuf> {
    path.canonicalize()
        .with_context(|| format!("cannot resolve {}", path.display()))
}

/// The path of the file itself, also if it is a link to another file
pub fn own_path(path: &Path) -> Result<PathBuf> {
    match path.file_name() {
        Some(name) if path.is_symlink() => Ok(canonical(folder(path))?.join(name)),
        _ => canonical(path),
    }
}

/// The folder that `path` is in
pub fn folder(path: &Path) -> &Path {
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty());
    folder.unwrap_or(Path::new("."))
}

/// Whether there is a `.gitignore` above the repository of `root`. It must not count, which is only
/// so if git is required. But then, rules do not apply to repositories inside this one either.
fn is_below_other_rules(root: &Path) -> bool {
    let is_outside = |folder: &&Path| !folder.join(".git").exists();
    let mut above = root.ancestors().skip_while(is_outside).skip(1);
    above.any(|folder| folder.join(".gitignore").exists())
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
