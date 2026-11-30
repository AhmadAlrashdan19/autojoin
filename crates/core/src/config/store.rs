use anyhow::{Context, Result, anyhow, bail};
use chrono::{Datelike, Local};
use serde::Deserialize;
use std::{fs, path::Path};

use super::browser::resolve_browser;
use super::edit;
use super::meeting::Meeting;
use super::paths;
use super::settings::Settings;

/// A meeting is picked when "now" is within this many minutes of its start time.
const PICK_WINDOW_MIN: i64 = 20;

pub struct Config {
    pub settings: Settings,
    meetings: Vec<Meeting>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    configurations: Settings,
    #[serde(default)]
    meetings: Vec<Meeting>,
}

fn parse(text: &str, origin: &Path) -> Result<ConfigFile> {
    let file: ConfigFile =
        toml::from_str(text).with_context(|| format!("Invalid TOML in {}", origin.display()))?;
    let cfg = &file.configurations;

    if !cfg.home_url.starts_with("https://") {
        bail!("Config: Home URL must start with https://");
    }

    if !cfg.email.contains('@') {
        bail!("Config: Email looks invalid");
    }

    let mut seen: Vec<String> = Vec::new();
    for meeting in &file.meetings {
        if meeting.name.trim().is_empty() {
            bail!("Config: A meeting has an empty name");
        }

        let key = meeting.name.to_lowercase();
        if seen.contains(&key) {
            bail!("Config: Duplicate meeting name '{}'", meeting.name);
        }
        seen.push(key);

        if !meeting.link.starts_with("https://") {
            bail!(
                "Config: Meeting '{}' link must start with https://",
                meeting.name
            );
        }

        if meeting.days.is_empty() {
            bail!("Config: Meeting '{}' days is empty", meeting.name);
        }

        meeting.schedule()?;
    }
    Ok(file)
}

/// Read, edit, validate, then replace the file atomically (follows symlinks).
fn update_file(edit_fn: impl FnOnce(&str) -> Result<String>) -> Result<()> {
    let path = fs::canonicalize(paths::config_file()?)
        .context("Cannot resolve config path")?; // Follows the symlink
    let text = fs::read_to_string(&path)
        .with_context(|| format!("Cannot read {}", path.display()))?;
    let new_content = edit_fn(&text)?;
    parse(&new_content, &path).context("Edit would produce an invalid config")?;

    let perms = fs::metadata(&path)?.permissions();
    let tmp_path = path.with_file_name("config-tmp.toml");
    fs::write(&tmp_path, &new_content)
        .with_context(|| format!("Cannot write in the tmp file {}", tmp_path.display()))?;
    fs::set_permissions(&tmp_path, perms)?; // Keeps the permissions
    fs::rename(&tmp_path, &path)
        .with_context(|| format!("Cannot rename the tmp file {}", tmp_path.display()))?;
    Ok(())
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = paths::config_file()?;
        let text = fs::read_to_string(&path).with_context(|| {
            format!("Cannot read {}", path.display())
        })?;
        let file = parse(&text, &path)?;
        Ok(Config {
            settings: file.configurations,
            meetings: file.meetings,
        })
    }

    pub fn meetings(&self) -> &[Meeting] {
        &self.meetings
    }

    pub fn pick(&self, selector: Option<&str>) -> Result<&Meeting> {
        let names = || {
            self.meetings
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };

        if self.meetings.is_empty() {
            bail!("Config: No [[meetings]] defined");
        }

        if let Some(name) = selector {
            return self
                .meetings
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| anyhow!("No meeting named '{name}'. Known: {}", names()));
        }

        let now = Local::now();
        let today = now.weekday();
        let mut best: Option<(&Meeting, i64)> = None;

        for meeting in &self.meetings {
            let (days, time) = meeting.schedule()?;

            if !days.contains(&today) {
                continue;
            }

            let diff = (now.time() - time).num_minutes().abs();
            if diff <= PICK_WINDOW_MIN && best.is_none_or(|(_, d)| diff < d) {
                best = Some((meeting, diff));
            }
        }

        best.map(|(m, _)| m).ok_or_else(|| {
            anyhow!(
                "No meeting scheduled near {} on {today}. Known: {}. Use --meeting <name>",
                now.format("%H:%M"),
                names()
            )
        })
    }

    pub fn set_browser_as_default(browser: &str) -> Result<()> {
        let _ = resolve_browser(browser)?;
        update_file(|t| edit::set_browser_in_toml(t, browser))
    }

    pub fn upsert_meeting(m: &Meeting) -> Result<()> {
        update_file(|t| edit::upsert_meeting_in_toml(t, m))
    }

    pub fn remove_meeting(name: &str) -> Result<()> {
        update_file(|t| edit::remove_meeting_in_toml(t, name))
    }

    pub fn save_settings(s: &Settings) -> Result<()> {
        update_file(|t| {
            let t = edit::set_setting_in_toml(t, "home_url", s.home_url.as_str().into())?;
            let t = edit::set_setting_in_toml(&t, "email", s.email.as_str().into())?;
            let t = edit::set_setting_in_toml(&t, "browser", s.browser.as_str().into())?;
            edit::set_setting_in_toml(&t, "stay_minutes", (s.stay_minutes as i64).into())
        })
    }
}