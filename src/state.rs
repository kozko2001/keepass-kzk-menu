use crate::config;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct UsedEntry {
    pub uuid: String,
    pub title: String,
}

pub struct State {
    pub last_used: Vec<UsedEntry>,
}

impl State {
    pub fn load(config: &config::Config) -> Result<Self, Box<dyn std::error::Error>> {
        let path = config::data_dir().join("state");
        if !path.exists() {
            return Ok(State {
                last_used: Vec::new(),
            });
        }

        let contents = fs::read_to_string(&path)?;
        let mut last_used = Vec::new();
        for line in contents.lines() {
            let parts: Vec<&str> = line.splitn(3, '|').collect();
            if parts.len() >= 2 {
                last_used.push(UsedEntry {
                    uuid: parts[0].to_string(),
                    title: parts[1].to_string(),
                });
            }
        }
        last_used.truncate(config.max_last_used);
        Ok(State { last_used })
    }

    pub fn record_use(&mut self, uuid: &str, title: &str, max: usize) {
        self.last_used.retain(|u| u.uuid != uuid);
        self.last_used.insert(
            0,
            UsedEntry {
                uuid: uuid.to_string(),
                title: title.to_string(),
            },
        );
        self.last_used.truncate(max);
    }

    pub fn forget_use(&mut self, uuid: &str) {
        self.last_used.retain(|u| u.uuid != uuid);
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let dir = config::data_dir();
        fs::create_dir_all(&dir)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let contents: String = self
            .last_used
            .iter()
            .map(|u| format!("{}|{}|{}\n", u.uuid, u.title, now))
            .collect();
        fs::write(dir.join("state"), contents)?;
        Ok(())
    }
}
