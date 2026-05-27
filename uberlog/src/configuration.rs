use std::fs;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tracing::info;
use ubercore::instruction_parser::Aliases;

const APP_NAME: &str = "uberlog";
const CONFIG_FILE: &str = "config.yaml";
const DEFAULT_CONFIG: &str = "\
# Example configuration
aliases:
  # Example alias to apply yellow highlight with only `fy` instead of `fh yellow`
  \":fy\": \":fh yellow\"
";

#[derive(Debug, PartialEq, Serialize, Deserialize, Clone, Default)]
pub struct AppConfiguration {
    #[serde(default)]
    pub aliases: Aliases,
}

impl AppConfiguration {
    /// Load the configuration file
    ///
    /// It will create a new file if it does not exist
    pub fn load_config() -> Result<Self> {
        let p = dirs::config_dir().map(|b| b.join(APP_NAME).join(CONFIG_FILE)).context("could not determine config directory")?;

        if !p.exists() {
            info!("Config file does not exist, creating default at {}", p.display());
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create config directory: {}", parent.display()))?;
            }
            fs::write(&p, DEFAULT_CONFIG)
                .with_context(|| format!("failed to write default config file: {}", p.display()))?;
        }

        let config_text = fs::read_to_string(&p)
            .with_context(|| format!("failed to read config file: {}", p.display()))?;

        let config: Self = serde_yaml::from_str(&config_text)
            .with_context(|| format!("failed to deserialize config file: {}", p.display()))?;

        Ok(config)
    }

}
