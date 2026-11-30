use anyhow::{Context, Result};
use std::fs;

use crate::configurations::config::Config;

const EXAMPLE_FILE: &str = "config.example.toml";

pub fn create_config_file() -> Result<()> {
    let cfg = Config::path()?;
    if cfg.exists() { return Ok(()); }
    let example = cfg.with_file_name(EXAMPLE_FILE);

    let bytes = fs::copy(&example, &cfg).with_context(|| {
        format!(
            r#"Cannot copy "{}" to "{}""#,
            example.display(),
            cfg.display()
        )
    })?;
    println!(
        "Copied {} bytes. {} created successfully.",
        bytes,
        cfg.display()
    );
    Ok(())
}
