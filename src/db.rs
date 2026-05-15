use keepass::db::NodeRef;
use keepass::{Database, DatabaseKey};
use std::fs::File;

pub struct Entry {
    pub uuid: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub totp_uri: Option<String>,
}

pub fn open(path: &str, password: &str) -> Result<Vec<Entry>, Box<dyn std::error::Error>> {
    let mut file =
        File::open(path).map_err(|e| format!("Cannot open database '{}': {}", path, e))?;
    let key = DatabaseKey::new().with_password(password);
    let db = Database::open(&mut file, key).map_err(|_| "Wrong password or corrupt database")?;

    let mut entries = Vec::new();
    for node in &db.root {
        if let NodeRef::Entry(e) = node {
            let title = e.get_title().unwrap_or("(no title)").to_string();
            entries.push(Entry {
                uuid: format!("{}", e.uuid),
                title,
                username: e.get_username().unwrap_or("").to_string(),
                password: e.get_password().unwrap_or("").to_string(),
                totp_uri: e.get("otp").map(|s| s.to_string()),
            });
        }
    }

    Ok(entries)
}
