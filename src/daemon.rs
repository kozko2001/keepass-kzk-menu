use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct WireEntry {
    pub uuid: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub totp_uri: Option<String>,
}

pub fn socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("keepass-kzk-menu.sock")
}

/// Bind the Unix socket. Call before signalling readiness to the spawner.
pub fn bind() -> Result<UnixListener, Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;
    let path = socket_path();
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

/// Accept connections and serve entries until the idle timeout elapses.
/// A negative timeout_secs disables auto-lock.
pub fn serve(
    listener: UnixListener,
    entries: Vec<WireEntry>,
    timeout_secs: i64,
) -> Result<(), Box<dyn std::error::Error>> {
    let last_activity = Arc::new(AtomicU64::new(now_secs()));
    let entries = Arc::new(entries);

    // Watchdog thread: clean up and exit after idle timeout (skipped when timeout < 0)
    if timeout_secs >= 0 {
        let la = last_activity.clone();
        let path = socket_path();
        let timeout = timeout_secs as u64;
        thread::spawn(move || loop {
            thread::sleep(Duration::from_secs(10));
            if now_secs().saturating_sub(la.load(Ordering::Relaxed)) >= timeout {
                let _ = fs::remove_file(&path);
                std::process::exit(0);
            }
        });
    }

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                last_activity.store(now_secs(), Ordering::Relaxed);
                let entries = entries.clone();
                thread::spawn(move || {
                    let _ = handle_client(stream, &entries);
                });
            }
            Err(_) => break,
        }
    }

    Ok(())
}

fn handle_client(stream: UnixStream, entries: &[WireEntry]) -> std::io::Result<()> {
    let mut reader = BufReader::new(&stream);
    let mut writer = &stream;
    let mut cmd = String::new();
    reader.read_line(&mut cmd)?;

    match cmd.trim() {
        "LIST" => {
            let json = serde_json::to_string(entries)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            writeln!(writer, "{}", json)?;
        }
        "LOCK" => {
            writeln!(writer, "OK")?;
            writer.flush()?;
            let _ = fs::remove_file(socket_path());
            std::process::exit(0);
        }
        _ => {}
    }

    Ok(())
}

/// Request the entry list from the running daemon.
pub fn get_entries() -> Result<Vec<WireEntry>, Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(socket_path())?;
    writeln!(stream, "LIST")?;
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(serde_json::from_str(line.trim())?)
}

/// Tell the running daemon to lock itself.
pub fn lock() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(socket_path())?;
    writeln!(stream, "LOCK")?;
    let mut reader = BufReader::new(&stream);
    let mut response = String::new();
    reader.read_line(&mut response)?;
    if response.trim() != "OK" {
        return Err("Daemon did not acknowledge lock request".into());
    }
    Ok(())
}

/// Spawn the daemon subprocess and block until it signals readiness on stdout.
/// Returns an error if the daemon exits without signalling (e.g. password cancelled).
pub fn spawn_and_wait() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::process::CommandExt;

    let exe = std::env::current_exe()?;
    let mut child = std::process::Command::new(&exe)
        .arg("--daemon")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped()) // readiness signal channel
        .stderr(std::process::Stdio::null())
        .process_group(0) // detach from parent's process group
        .spawn()?;

    let stdout = child.stdout.take().ok_or("daemon has no stdout")?;
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    if line.trim() == "OK" {
        Ok(())
    } else {
        Err("Daemon failed to start (password cancelled or wrong)".into())
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
