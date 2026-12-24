//! Writes a file all at once, so that a full disk or a crash never leaves half of it.

use std::{fs, path::Path, process};

use anyhow::{Result, ensure};

use crate::files::folder;

/// Writes through a link, so that the link stays.
pub fn replace(file: &Path, content: &[u8]) -> Result<()> {
    fs::create_dir_all(folder(file))?;
    let Ok(file) = file.canonicalize() else {
        // There is no old content that could get lost.
        return Ok(fs::write(file, content)?);
    };
    let permissions = fs::metadata(&file)?.permissions();
    ensure!(!permissions.readonly(), "the file is read-only");
    let new = file.with_extension(format!("{}.tmp", process::id()));
    let written = fs::write(&new, content)
        .and_then(|()| fs::set_permissions(&new, permissions))
        .and_then(|()| fs::rename(&new, &file));
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    Ok(written?)
}
