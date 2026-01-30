use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct UserConfig {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct TicketConfig {
    pub from_station: String,
    pub to_station: String,
    pub date: String,
    pub train_number: String,
    pub seat_type: String,
}

#[derive(Debug, Deserialize)]
pub struct SettingsConfig {
    pub poll_interval: u64,
    #[allow(dead_code)]
    pub max_retries: u32, // 最大重试次数
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub user: UserConfig,
    pub ticket: TicketConfig,
    pub settings: SettingsConfig,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
}
