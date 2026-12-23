//! The JSON files in which the agents look for hooks.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Map, Serializer, Value, ser::PrettyFormatter};

use crate::files::folder;

/// The content of one file; empty if there is no file
pub struct Settings {
    file: PathBuf,
    /// As it was read, to keep its style
    text: String,
    pub content: Map<String, Value>,
}

impl Settings {
    pub fn read(file: &Path) -> Result<Self> {
        let text = match fs::read_to_string(file) {
            Err(error) if error.kind() == ErrorKind::NotFound => "{}\n".to_owned(),
            text => text.with_context(|| format!("cannot read {}", file.display()))?,
        };
        let content = parse(&text).with_context(|| format!("invalid {}", file.display()))?;
        let file = file.to_path_buf();
        Ok(Self {
            file,
            text,
            content,
        })
    }

    /// Writes through a link, so that the link stays.
    pub fn write(&self) -> Result<()> {
        let write = || {
            fs::create_dir_all(folder(&self.file))?;
            fs::write(&self.file, self.styled()?)
        };
        write().with_context(|| format!("cannot write {}", self.file.display()))
    }

    /// Deletes the file, and its folder if that is empty then.
    pub fn delete(&self) -> Result<()> {
        // Others may use the file that a link leads to, but it must not keep our hook.
        if self.file.is_symlink() {
            return self.write();
        }
        fs::remove_file(&self.file)
            .with_context(|| format!("cannot delete {}", self.file.display()))?;
        let folder = folder(&self.file);
        if !folder.is_symlink() {
            // Fails if the folder is not empty, which is fine.
            let _ = fs::remove_dir(folder);
        }
        Ok(())
    }

    /// The content with the indentation and the line ends that the file had
    fn styled(&self) -> serde_json::Result<String> {
        let formatter = PrettyFormatter::with_indent(self.indentation().as_bytes());
        let mut json = Vec::new();
        self.content
            .serialize(&mut Serializer::with_formatter(&mut json, formatter))?;
        let mut json = String::from_utf8_lossy(&json).into_owned();
        if self.text.ends_with('\n') {
            json.push('\n');
        }
        // A line end inside a string is always escaped.
        let is_windows = self.text.contains("\r\n");
        Ok(if is_windows {
            json.replace('\n', "\r\n")
        } else {
            json
        })
    }

    fn indentation(&self) -> &str {
        let indentation = |line| {
            let content = str::trim_start_matches(line, [' ', '\t']);
            &line[..line.len() - content.len()]
        };
        let mut found = self.text.lines().map(indentation);
        found.find(|spaces| !spaces.is_empty()).unwrap_or("  ")
    }
}

fn parse(text: &str) -> Result<Map<String, Value>> {
    let content: Map<String, Value> = serde_json::from_str(text)?;
    if let Some(hooks) = content.get("hooks") {
        let hooks = hooks.as_object().context("`hooks` is not an object")?;
        for (event, groups) in hooks {
            ensure!(groups.is_array(), "`{event}` in `hooks` is not a list");
        }
    }
    Ok(content)
}
