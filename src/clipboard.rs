use std::io::Write;
use std::time::Duration;
use wl_clipboard_rs::copy::{MimeType, Options, Source};

pub fn copy(text: &str, timeout_secs: u64) -> Result<(), Box<dyn std::error::Error>> {
    Options::new().copy(
        Source::Bytes(text.as_bytes().to_owned().into()),
        MimeType::Text,
    )?;

    if timeout_secs > 0 {
        std::thread::sleep(Duration::from_secs(timeout_secs));
        // Replace clipboard with empty content, causing the serving child to exit
        Options::new().copy(Source::Bytes(vec![].into()), MimeType::Text)?;
    }

    Ok(())
}

/// Type text into the currently focused Wayland window via wtype.
/// Text is passed through stdin to avoid exposure in /proc/<pid>/cmdline.
pub fn type_to_window(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::process::{Command, Stdio};

    let mut child = Command::new("wtype")
        .arg("-")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch wtype: {}", e))?;

    child
        .stdin
        .as_mut()
        .ok_or("Failed to open wtype stdin")?
        .write_all(text.as_bytes())?;

    let status = child.wait()?;
    if !status.success() {
        return Err("wtype exited with an error".into());
    }

    Ok(())
}
