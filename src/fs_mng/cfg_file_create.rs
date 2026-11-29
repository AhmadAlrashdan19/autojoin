use std::{fs, path::Path};
use anyhow::{Context, Result};

const CONFIG_PATH: &str = "./config.toml";
const EXAMPLE_PATH: &str = "./config.example.toml";

pub fn create_config_file() -> Result<()> {
    if Path::new(CONFIG_PATH).exists() {
        eprintln!(r#"The config file "config.toml" is already exist"#);
        return Ok(());
    }

    let bytes = fs::copy(EXAMPLE_PATH, CONFIG_PATH)
        .context(r#"Cannot copy "config.example.toml" to "config.toml""#)?;
    println!("Copied {} bytes. \"config.toml\" created successfully.", bytes);
    Ok(())
}