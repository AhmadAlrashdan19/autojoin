use anyhow::{Context, Result};
use std::{fs, path::PathBuf};

use super::paths;

const EXAMPLE: &str = include_str!("../../../../config.example.toml");

/// Returns `Some(path)` if a new config file was created.
pub fn create_config_file() -> Result<Option<PathBuf>> {
    let cfg = paths::config_file()?;
    if cfg.exists() {
        return Ok(None);
    }
    if let Some(dir) = cfg.parent() {
        fs::create_dir_all(dir)
            .with_context(|| format!("Cannot create {}", dir.display()))?;
    }
    fs::write(&cfg, EXAMPLE)
        .with_context(|| format!("Cannot write {}", cfg.display()))?;
    Ok(Some(cfg))
}
