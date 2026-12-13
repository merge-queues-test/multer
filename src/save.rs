//! Convenience helpers for persisting uploaded fields.

use std::path::{Path, PathBuf};

use crate::Field;

/// Stores an uploaded file in `dir`, under the file name the client sent.
pub async fn save_to_dir(field: Field<'_>, dir: &Path) -> std::io::Result<PathBuf> {
    let name = field.file_name().unwrap_or("upload.bin").to_owned();
    let data = field.bytes().await.map_err(std::io::Error::other)?;
    let path = dir.join(&name);
    std::fs::write(&path, &data)?;
    Ok(path)
}
