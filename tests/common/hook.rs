//! A small game with its own home and cache folder, and an agent that calls the hook in it.

use std::{
    collections::BTreeMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime},
};

use serde_json::{Value, json};

use super::git;

/// Where the agents look for hooks
pub const CLAUDE: &str = ".claude/settings.json";
pub const CODEX: &str = ".codex/hooks.json";

/// What an agent really sent; only the ids and paths were replaced
#[derive(Clone, Copy)]
pub struct Agent {
    pub start: &'static str,
    pub stop: &'static str,
    /// The stop after the hook sent the agent back
    pub stop_active: &'static str,
}

pub const CLAUDE_CODE: Agent = Agent {
    start: include_str!("../hook-inputs/claude-SessionStart.json"),
    stop: include_str!("../hook-inputs/claude-Stop.json"),
    stop_active: include_str!("../hook-inputs/claude-Stop-active.json"),
};

pub const CODEX_CLI: Agent = Agent {
    start: include_str!("../hook-inputs/codex-SessionStart.json"),
    stop: include_str!("../hook-inputs/codex-Stop.json"),
    stop_active: include_str!("../hook-inputs/codex-Stop-active.json"),
};

pub struct Answer {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub struct Game {
    /// Holds all other folders
    pub root: PathBuf,
    /// The project folder, which is also the `cwd` of the agent
    pub folder: PathBuf,
    pub home: PathBuf,
    pub agent: Agent,
    /// Whether `XDG_CACHE_HOME` is set
    pub has_xdg_cache: bool,
    /// More environment variables
    pub env: Vec<(&'static str, &'static str)>,
}

impl Game {
    /// Creates a project that is in git. No other test may use `name`.
    pub fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("hook")
            .join(name);
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        let game = Self {
            folder: root.join("game"),
            home: root.join("home"),
            root,
            agent: CLAUDE_CODE,
            has_xdg_cache: true,
            env: Vec::new(),
        };
        for folder in ["game/.git", "home", "elsewhere"] {
            fs::create_dir_all(game.root.join(folder)).unwrap();
        }
        for (file, text) in files {
            game.write(file, text);
        }
        game
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.folder.join(file)).unwrap()
    }

    pub fn json(&self, file: &str) -> Value {
        serde_json::from_str(&self.read(file)).unwrap()
    }

    pub fn rename(&self, from: &str, to: &str) {
        fs::rename(self.folder.join(from), self.folder.join(to)).unwrap();
    }

    /// Runs the binary in the project folder.
    pub fn call(&self, args: &[&str]) -> (i32, String) {
        let answer = finish(self.command(&self.folder, args), b"");
        let output = answer.stdout + &answer.stderr;
        (answer.code, output.replace('\\', "/"))
    }

    pub fn install(&self) {
        let (code, output) = self.call(&["hook", "install"]);
        assert_eq!(code, 0, "{output}");
    }

    fn command(&self, folder: &Path, args: &[&str]) -> Command {
        let mut command = self.command_of(env!("CARGO_BIN_EXE_gdtoolkit"), folder);
        command.args(args);
        command
    }

    /// Any program, with the home and cache folder of this game
    pub fn command_of(&self, program: &str, folder: &Path) -> Command {
        let mut command = Command::new(program);
        git::isolate(&mut command);
        command
            .current_dir(folder)
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("LOCALAPPDATA", self.root.join("cache"))
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .envs(self.env.iter().copied());
        if !self.has_xdg_cache {
            command.env_remove("XDG_CACHE_HOME");
        }
        command
    }

    /// The input of the agent in this project
    pub fn input(&self, sample: &str) -> Value {
        let mut input: Value = serde_json::from_str(sample).unwrap();
        input["cwd"] = json!(self.folder);
        input
    }

    /// The agent starts or resumes a session.
    pub fn start(&self) {
        assert_eq!(self.tell(&self.input(self.agent.start)), None);
    }

    /// The agent finishes a turn. Returns what it is told, if it is sent back.
    pub fn stop(&self) -> Option<String> {
        self.tell(&self.input(self.agent.stop))
    }

    /// The agent finishes the work it was sent back for.
    pub fn stop_active(&self) -> Option<String> {
        self.tell(&self.input(self.agent.stop_active))
    }

    /// The findings and warnings that the agent is told when it finishes a turn
    pub fn findings(&self) -> Vec<String> {
        findings(&self.stop().unwrap_or_default())
    }

    /// A session in `cwd` with one turn that adds a bad function to `file`, a path below the
    /// project folder. Returns the findings.
    pub fn turn_in(&self, cwd: &Path, file: &str) -> Vec<String> {
        let send = |sample| {
            let mut input = self.input(sample);
            input["cwd"] = json!(cwd);
            self.tell(&input)
        };
        assert_eq!(send(self.agent.start), None);
        self.write(file, &super::function("dash", 11));
        findings(&send(self.agent.stop).unwrap_or_default())
    }

    /// Sends an input that is not a mistake.
    pub fn tell(&self, input: &Value) -> Option<String> {
        let answer = self.send(input.to_string().as_bytes());
        assert_eq!(answer.code, 0, "{}", answer.stderr);
        reason(&answer.stdout)
    }

    /// Runs the hook in a folder that has nothing to do with the project.
    pub fn send(&self, input: &[u8]) -> Answer {
        self.send_from(&self.root.join("elsewhere"), &["hook", "run"], input)
    }

    /// Checks what has to be true for every input.
    pub fn send_from(&self, folder: &Path, args: &[&str], input: &[u8]) -> Answer {
        let before = self.files();
        let answer = finish(self.command(folder, args), input);
        let Answer {
            code,
            stdout,
            stderr,
        } = &answer;
        // 2 would block the agent.
        assert!([0, 1].contains(code), "exit code {code}: {stderr}");
        assert_eq!(self.files(), before, "only the cache may change");
        if *code == 0 {
            assert_eq!(stderr, "");
        } else {
            assert!(stderr.starts_with("error: "), "{stderr}");
            assert_eq!(stdout, "", "{stderr}");
        }
        answer
    }

    /// The folder for the snapshots
    pub fn sessions(&self) -> PathBuf {
        // The home folder can be a link to another folder of this game.
        let home = fs::read_link(&self.home).map(|folder| self.root.join(folder));
        let home = home.unwrap_or_else(|_| self.home.clone());
        let cache = if cfg!(target_os = "macos") {
            home.join("Library/Caches")
        } else if cfg!(unix) && !self.has_xdg_cache {
            home.join(".cache")
        } else {
            self.root.join("cache")
        };
        cache.join("gdtoolkit").join("sessions")
    }

    pub fn snapshots(&self) -> Vec<PathBuf> {
        let files = fs::read_dir(self.sessions()).into_iter().flatten();
        files.map(|file| file.unwrap().path()).collect()
    }

    /// The only snapshot
    pub fn snapshot(&self) -> PathBuf {
        let mut files = self.snapshots();
        assert_eq!(files.len(), 1, "{files:?}");
        files.remove(0)
    }

    /// Everything outside the folder for the snapshots, with its content
    pub fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        list(&self.root, &mut files);
        let sessions = self.sessions();
        files.retain(|path, _| !path.starts_with(&sessions) && !sessions.starts_with(path));
        files
    }
}

fn list(folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() && !path.is_symlink() {
            list(&path, files);
        }
        let content = match fs::read_link(&path) {
            Ok(target) => target.display().to_string().into_bytes(),
            Err(_) => fs::read(&path).unwrap_or_default(),
        };
        files.insert(path, content);
    }
}

fn finish(mut command: Command, input: &[u8]) -> Answer {
    let pipes = command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = pipes.stderr(Stdio::piped()).spawn().unwrap();
    // The write fails if the program ends without reading everything.
    let _ = child.stdin.take().unwrap().write_all(input);
    let output = child.wait_with_output().unwrap();
    Answer {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// What the agent is told. The answer has to be one line of JSON without other fields.
fn reason(stdout: &str) -> Option<String> {
    if stdout.is_empty() {
        return None;
    }
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    let mut answer: Value = serde_json::from_str(stdout).unwrap();
    let reason = answer["reason"].take();
    assert_eq!(answer, json!({"decision": "block", "reason": null}));
    Some(reason.as_str().unwrap().to_owned())
}

/// The lines about files, with `/` in the paths on every system
pub fn findings(reason: &str) -> Vec<String> {
    let lines = reason.lines().filter(|line| line.contains(".gd"));
    lines.map(|line| line.replace('\\', "/")).collect()
}

/// Lets a file look as if it was written some days ago.
pub fn date_back(file: &Path, days: u64) -> SystemTime {
    let time = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
    let options = fs::File::options().write(true).open(file);
    options.unwrap().set_modified(time).unwrap();
    // The disk may round it.
    modified(file)
}

pub fn modified(file: &Path) -> SystemTime {
    fs::metadata(file).unwrap().modified().unwrap()
}
