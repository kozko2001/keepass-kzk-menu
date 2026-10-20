mod clipboard;
mod config;
mod daemon;
mod db;
mod fuzzel;
mod state;
mod totp;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--daemon") {
        return run_daemon_mode();
    }

    if args.iter().any(|a| a == "--lock") {
        daemon::lock().map_err(|_| "Daemon is not running")?;
        eprintln!("Database locked.");
        return Ok(());
    }

    run_client_mode()
}

fn run_daemon_mode() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;

    let config = config::Config::load()?;
    let password = fuzzel::prompt_password()?;
    let entries = db::open(&config.database_path, &password)?;

    let mut password_bytes = password.into_bytes();
    password_bytes.fill(0);
    drop(password_bytes);

    let wire_entries: Vec<daemon::WireEntry> = entries
        .into_iter()
        .map(|e| daemon::WireEntry {
            uuid: e.uuid,
            title: e.title,
            username: e.username,
            password: e.password,
            totp_uri: e.totp_uri,
        })
        .collect();

    let listener = daemon::bind()?;

    // Signal readiness to the spawning client process
    writeln!(std::io::stdout(), "OK")?;
    std::io::stdout().flush()?;

    daemon::serve(listener, wire_entries, config.daemon_timeout)
}

fn run_client_mode() -> Result<(), Box<dyn std::error::Error>> {
    let config = config::Config::load()?;

    let wire_entries = match daemon::get_entries() {
        Ok(e) => e,
        Err(_) => {
            daemon::spawn_and_wait()?;
            daemon::get_entries()?
        }
    };

    let entries: Vec<db::Entry> = wire_entries
        .into_iter()
        .map(|e| db::Entry {
            uuid: e.uuid,
            title: e.title,
            username: e.username,
            password: e.password,
            totp_uri: e.totp_uri,
        })
        .collect();

    if entries.is_empty() {
        return Err("No entries found in database".into());
    }

    let mut app_state = state::State::load(&config)?;
    let items = build_items(&entries, &app_state);

    let (selection, unstar_requested) = match fuzzel::pick(&items, "KeePass> ")? {
        Some(fuzzel::Pick::Selected(s)) => (s, false),
        Some(fuzzel::Pick::Custom {
            number: 1,
            selection,
        }) => (selection, true),
        Some(fuzzel::Pick::Custom { .. }) => return Ok(()),
        None => return Ok(()),
    };

    let (label, action) = parse_selection(&selection);
    let entry = entries
        .iter()
        .find(|e| entry_label(e) == label)
        .ok_or_else(|| format!("Entry '{}' not found", label))?;

    if unstar_requested {
        app_state.forget_use(&entry.uuid);
        app_state.save()?;
        return Ok(());
    }

    let value = match action.as_str() {
        "password" => entry.password.clone(),
        "username" => entry.username.clone(),
        "totp" => {
            let uri = entry
                .totp_uri
                .as_ref()
                .ok_or("No TOTP configured for this entry")?;
            totp::generate(uri, config.unsecure_totp)?
        }
        _ => return Err(format!("Unknown action: {}", action).into()),
    };

    if config.type_to_window {
        clipboard::type_to_window(&value)?;
    }
    if config.copy_to_clipboard {
        clipboard::copy(&value, config.clipboard_timeout)?;
    }

    app_state.record_use(&entry.uuid, &entry.title, config.max_last_used);
    app_state.save()?;

    Ok(())
}

fn build_items(entries: &[db::Entry], state: &state::State) -> Vec<String> {
    let last_used_uuids: Vec<&str> = state.last_used.iter().map(|u| u.uuid.as_str()).collect();
    let mut items = Vec::new();

    for used in &state.last_used {
        if let Some(entry) = entries.iter().find(|e| e.uuid == used.uuid) {
            push_entry(&mut items, entry, "★ ");
        }
    }

    let mut rest: Vec<&db::Entry> = entries
        .iter()
        .filter(|e| !last_used_uuids.contains(&e.uuid.as_str()))
        .collect();
    rest.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    for entry in rest {
        push_entry(&mut items, entry, "  ");
    }

    items
}

fn entry_label(entry: &db::Entry) -> String {
    if entry.username.is_empty() {
        entry.title.clone()
    } else {
        format!("{} {}", entry.title, entry.username)
    }
}

fn push_entry(items: &mut Vec<String>, entry: &db::Entry, prefix: &str) {
    let label = entry_label(entry);
    if !entry.username.is_empty() {
        items.push(format!("{}[USER] {}", prefix, label));
    }
    items.push(format!("{}[PASS] {}", prefix, label));
    if entry.totp_uri.is_some() {
        items.push(format!("{}[TOTP] {}", prefix, label));
    }
}

fn parse_selection(selection: &str) -> (String, String) {
    let s = selection.trim_start_matches(|c: char| c == '★' || c == ' ');
    if let Some(title) = s.strip_prefix("[PASS] ") {
        return (title.to_string(), "password".to_string());
    }
    if let Some(title) = s.strip_prefix("[USER] ") {
        return (title.to_string(), "username".to_string());
    }
    if let Some(title) = s.strip_prefix("[TOTP] ") {
        return (title.to_string(), "totp".to_string());
    }
    (s.to_string(), "password".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(uuid: &str, username: &str, has_totp: bool) -> db::Entry {
        db::Entry {
            uuid: uuid.to_string(),
            title: "site.example".to_string(),
            username: username.to_string(),
            password: format!("password-{}", uuid),
            totp_uri: has_totp.then(|| "otpauth://totp/site.example?secret=TEST".to_string()),
        }
    }

    #[test]
    fn displays_login_on_all_actions() {
        let mut items = Vec::new();
        push_entry(&mut items, &entry("1", "alice", true), "  ");
        assert_eq!(
            items,
            [
                "  [USER] site.example alice",
                "  [PASS] site.example alice",
                "  [TOTP] site.example alice",
            ]
        );
    }

    #[test]
    fn omits_missing_username_and_totp_without_extra_spacing() {
        let mut items = Vec::new();
        push_entry(&mut items, &entry("1", "", false), "  ");
        assert_eq!(items, ["  [PASS] site.example"]);

        items.clear();
        push_entry(&mut items, &entry("1", "", true), "  ");
        assert_eq!(items, ["  [PASS] site.example", "  [TOTP] site.example"]);

        items.clear();
        push_entry(&mut items, &entry("1", "alice", false), "  ");
        assert_eq!(
            items,
            ["  [USER] site.example alice", "  [PASS] site.example alice"]
        );
    }

    #[test]
    fn resolves_each_action_for_matching_title_and_login() {
        let entries = [entry("1", "alice", true), entry("2", "bob smith", true)];
        for prefix in ["  ", "★ "] {
            let mut items = Vec::new();
            push_entry(&mut items, &entries[1], prefix);
            for (item, expected_action) in items.iter().zip(["username", "password", "totp"]) {
                let (label, action) = parse_selection(item);
                let selected = entries.iter().find(|e| entry_label(e) == label).unwrap();
                assert_eq!(selected.uuid, "2");
                assert_eq!(action, expected_action);
            }
        }
    }

    #[test]
    fn preserves_recent_order_and_prefixes() {
        let entries = [entry("1", "alice", false), entry("2", "bob", false)];
        let state = state::State {
            last_used: vec![state::UsedEntry {
                uuid: "2".to_string(),
                title: "site.example".to_string(),
            }],
        };
        assert_eq!(
            build_items(&entries, &state),
            [
                "★ [USER] site.example bob",
                "★ [PASS] site.example bob",
                "  [USER] site.example alice",
                "  [PASS] site.example alice",
            ]
        );
    }
}
