//! Keeps the snapshots in the cache folder of the user, never in the project.

use std::{
    env,
    fs::{self, DirEntry},
    path::{Path, PathBuf},
    process,
    time::Duration,
};

use anyhow::{Context, Result};

use crate::{
    files::folder,
    hook::{hash::hash, snapshot::Snapshot},
};

const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The place for the snapshot of one session in one project
pub struct Store {
    file: PathBuf,
}

impl Store {
    /// The id comes from outside and could contain `../`, so only its hash is in the file name.
    pub fn new(session: &str, project: &Path) -> Result<Self> {
        let key = [session.as_bytes(), project.as_os_str().as_encoded_bytes()].join(&0);
        let name = format!("{:016x}.json", hash(&key));
        let file = cache()?.join("gdtoolkit").join("sessions").join(name);
        Ok(Self { file })
    }

    pub fn load(&self) -> Option<Snapshot> {
        Snapshot::read(&fs::read(&self.file).ok()?)
    }

    pub fn save(&self, snapshot: &Snapshot) -> Result<()> {
        let json = serde_json::to_vec(snapshot)?;
        self.replace(&json)
            .with_context(|| format!("cannot write the snapshot {}", self.file.display()))
    }

    /// Never leaves half a snapshot behind.
    fn replace(&self, json: &[u8]) -> Result<()> {
        fs::create_dir_all(folder(&self.file))?;
        let new = self.file.with_extension(format!("{}.tmp", process::id()));
        let written = fs::write(&new, json).and_then(|()| fs::rename(&new, &self.file));
        if written.is_err() {
            let _ = fs::remove_file(&new);
        }
        Ok(written?)
    }

    /// Deletes what other sessions left behind long ago. It does not matter if that fails.
    pub fn clean_up(&self) {
        let files = fs::read_dir(folder(&self.file)).into_iter().flatten();
        for file in files.flatten() {
            if file.path() != self.file && is_old(&file) {
                let _ = fs::remove_file(file.path());
            }
        }
    }
}

fn is_old(file: &DirEntry) -> bool {
    let written = file.metadata().and_then(|data| data.modified());
    let age = written.ok().and_then(|time| time.elapsed().ok());
    age.is_some_and(|age| age > MAX_AGE)
}

/// The cache folder of the user, as each system defines it
fn cache() -> Result<PathBuf> {
    let (variable, below_home) = if cfg!(windows) {
        (env::var_os("LOCALAPPDATA"), "AppData/Local")
    } else if cfg!(target_os = "macos") {
        (None, "Library/Caches")
    } else {
        (env::var_os("XDG_CACHE_HOME"), ".cache")
    };
    // A relative path would lead into the project.
    let is_absolute = |folder: &PathBuf| folder.is_absolute();
    let given = variable.map(PathBuf::from).filter(is_absolute);
    let usual = || Some(env::home_dir()?.join(below_home)).filter(is_absolute);
    given
        .or_else(usual)
        .context("cannot find the cache folder of the user")
}
