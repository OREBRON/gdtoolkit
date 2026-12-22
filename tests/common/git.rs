//! Small git repositories, cut off from the git setup of the machine.

use std::{
    env,
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, UNIX_EPOCH},
};

use super::run;

pub struct Repo {
    pub folder: PathBuf,
}

impl Repo {
    /// Commits `files` on `main`.
    pub fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if folder.exists() {
            fs::remove_dir_all(&folder).unwrap();
        }
        fs::create_dir_all(&folder).unwrap();
        let repo = Self { folder };
        repo.git(&["init", "-q", "-b", "main"]);
        for (file, text) in files {
            repo.write(file, text);
        }
        repo.commit();
        repo
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Moves a file without telling git.
    pub fn rename(&self, from: &str, to: &str) {
        fs::rename(self.folder.join(from), self.folder.join(to)).unwrap();
    }

    /// Gives a file the same old time on every call.
    pub fn date_back(&self, file: &str) {
        let file = File::options().write(true).open(self.folder.join(file));
        let time = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        file.unwrap().set_modified(time).unwrap();
    }

    pub fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "change"]);
    }

    /// Runs git and returns what it printed.
    pub fn git(&self, args: &[&str]) -> String {
        let mut command = Command::new("git");
        isolate(&mut command);
        let output = command.current_dir(&self.folder).args(args).output();
        let output = output.unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "git {args:?}: {error}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    /// Runs the binary with `--base main`.
    pub fn check(&self, args: &[&str]) -> (i32, String) {
        run(&self.folder, &[&["--base", "main"], args].concat())
    }
}

/// Fails unless the binary found no changed file.
pub fn assert_nothing_changed((code, output): (i32, String)) {
    assert_eq!(code, 0, "{output}");
    let verdict = "PASS: 0 over the limit in 0 changed files.\n";
    assert!(output.starts_with(verdict), "{output}");
}

/// Without this, a git hook that runs the tests would lend them its own repository, and a
/// folder without a repository would belong to the one of this project.
pub fn isolate(command: &mut Command) {
    for (name, _) in env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            command.env_remove(name);
        }
    }
    let config = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/gitconfig");
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", config)
        .env("GIT_CEILING_DIRECTORIES", env!("CARGO_TARGET_TMPDIR"));
}
