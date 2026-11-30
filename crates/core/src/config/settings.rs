use serde::Deserialize;

pub fn default_stay() -> u64 { 90 }
pub fn default_browser() -> String { "brave".into() }

/// Shared settings: `[configurations]` table.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub home_url: String,
    pub email: String,

    #[serde(default = "default_browser")]
    pub browser: String,

    #[serde(default = "default_stay")]
    pub stay_minutes: u64,
}
