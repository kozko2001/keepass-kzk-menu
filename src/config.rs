use std::env;
use std::fs;
use std::path::PathBuf;

pub struct Config {
    pub database_path: String,
    pub clipboard_timeout: u64,
    pub max_last_used: usize,
    pub daemon_timeout: i64,
    pub type_to_window: bool,
    pub copy_to_clipboard: bool,
    pub unsecure_totp: bool,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Config {
            database_path: env::var("KEEPASS_DB").unwrap_or_default(),
            clipboard_timeout: 30,
            max_last_used: 10,
            daemon_timeout: 300,
            type_to_window: false,
            copy_to_clipboard: true,
            unsecure_totp: false,
        };

        let config_file = config_dir().join("config");
        if config_file.exists() {
            let contents = fs::read_to_string(&config_file)?;
            for line in contents.lines() {
                let line = line.trim();
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                if let Some((key, value)) = line.split_once('=') {
                    match key.trim() {
                        "database_path" => {
                            if config.database_path.is_empty() {
                                config.database_path = value.trim().to_string();
                            }
                        }
                        "clipboard_timeout" => {
                            if let Ok(n) = value.trim().parse() {
                                config.clipboard_timeout = n;
                            }
                        }
                        "max_last_used" => {
                            if let Ok(n) = value.trim().parse() {
                                config.max_last_used = n;
                            }
                        }
                        "daemon_timeout" => {
                            if let Ok(n) = value.trim().parse() {
                                config.daemon_timeout = n;
                            }
                        }
                        "type_to_window" => {
                            config.type_to_window = matches!(value.trim(), "true" | "1" | "yes");
                        }
                        "copy_to_clipboard" => {
                            config.copy_to_clipboard = matches!(value.trim(), "true" | "1" | "yes");
                        }
                        "unsecure_totp" => {
                            config.unsecure_totp = matches!(value.trim(), "true" | "1" | "yes");
                        }
                        _ => {}
                    }
                }
            }
        }

        if config.database_path.is_empty() {
            return Err(
                "database_path not set. Add it to ~/.config/keepass-kzk-menu/config or set KEEPASS_DB".into(),
            );
        }

        Ok(config)
    }
}

pub fn config_dir() -> PathBuf {
    env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".config"))
        .join("keepass-kzk-menu")
}

pub fn data_dir() -> PathBuf {
    env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".local/share"))
        .join("keepass-kzk-menu")
}

fn home() -> PathBuf {
    PathBuf::from(env::var("HOME").expect("HOME not set"))
}
