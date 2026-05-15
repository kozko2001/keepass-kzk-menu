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
