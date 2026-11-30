use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::{env, path::PathBuf};

fn dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("", "", "autojoin").context("Cannot resolve home directory")
}

pub fn config_dir() -> Result<PathBuf> {
    Ok(dirs()?.config_dir().to_path_buf())
}

pub fn config_file() -> Result<PathBuf> {
    if let Some(p) = env::var_os("AUTOJOIN_CONFIG") {
        return Ok(PathBuf::from(p));
    }
    Ok(config_dir()?.join("config.toml"))
}

pub fn profile_dir(browser: &str) -> Result<PathBuf> {
    let name = std::path::Path::new(browser)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(browser);
    Ok(config_dir()?.join(format!("profile-{name}")))
}

pub fn screenshot_dir() -> PathBuf {
    let base = dirs()
        .ok()
        .and_then(|d| d.runtime_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(env::temp_dir);
    base.join("autojoin-screenshots")
}