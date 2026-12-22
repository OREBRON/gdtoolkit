//! Reads file contents from the git history. One git process answers all requests, because
//! starting one per file would be slow.

use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, ChildStdout, Stdio},
};

use anyhow::{Context, Result};

use crate::git::{Git, NOT_COMPLETE, NOT_STARTED};

/// The process that returns the contents
pub struct Blobs {
    process: Child,
    answers: BufReader<ChildStdout>,
}

impl Blobs {
    /// Starts git; it runs until this value is dropped.
    pub fn open(git: &Git) -> Result<Self> {
        let mut process = git
            .command(&["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context(NOT_STARTED)?;
        let answers = process.stdout.take().context("git has no output")?;
        Ok(Self {
            process,
            answers: BufReader::new(answers),
        })
    }

    /// The content of the object `id`. Waits for each answer before the next request, so
    /// neither pipe can fill up and block both sides.
    pub fn read(&mut self, id: &str) -> Result<Vec<u8>> {
        let requests = self.process.stdin.as_mut().context("git has no input")?;
        requests
            .write_all(format!("{id}\n").as_bytes())
            .context("git cat-file has stopped")?;
        let mut header = String::new();
        self.answers.read_line(&mut header)?;
        let header = header.trim_end();
        let size: usize = header
            .strip_prefix(&format!("{id} blob "))
            .and_then(|size| size.parse().ok())
            .with_context(|| format!("{NOT_COMPLETE} (git says `{header}`)"))?;
        let mut content = vec![0; size + 1];
        self.answers.read_exact(&mut content)?;
        content.pop();
        Ok(content)
    }
}

impl Drop for Blobs {
    /// Git may still be writing an answer that nobody reads after an error, so do not only wait.
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
