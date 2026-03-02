use serde::{Deserialize, Serialize};
use std::fs::read_to_string;
use std::{fs, io::Write, path::Path};
use tauri_plugin_log::log;
use toml::from_str;

const CONFIG_PATH: &str = "config.toml";

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub(crate) jira_host: String,
    pub(crate) credentials: Credentials,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub(crate) login: String,
    pub(crate) password: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            jira_host: "".to_string(),
            credentials: Credentials {
                login: "".to_string(),
                password: "".to_string(),
            },
        }
    }
}

pub fn create_config_file() -> Result<(), std::io::Error> {
    let config = Config::default();

    let toml_string = toml::to_string_pretty(&config).unwrap();

    let mut file = fs::File::create(CONFIG_PATH.to_string())?;
    file.write_all(toml_string.as_bytes())?;

    log::info!("Config file created at {}", CONFIG_PATH);

    Ok(())
}

pub fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    if !Path::new(CONFIG_PATH).try_exists().unwrap() {
        create_config_file().unwrap();
    }

    let content = read_to_string(CONFIG_PATH.to_string())?;
    let config: Config = from_str(&content)?;

    log::info!("{:#?}", config);

    Ok(config)
}
