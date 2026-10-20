use totp_rs::TOTP;

pub fn generate(uri: &str, unsecure: bool) -> Result<String, Box<dyn std::error::Error>> {
    let totp =
        if unsecure {
            // from_url_unchecked skips the ≥128-bit secret length check that KeePassXC doesn't enforce
            TOTP::from_url_unchecked(uri).map_err(|e| format!("Invalid TOTP URI: {}", e))?
        } else {
            TOTP::from_url(uri).map_err(|e| format!("Invalid TOTP URI: {}", e))?
        };
    let code = totp
        .generate_current()
        .map_err(|e| format!("TOTP generation failed: {}", e))?;
    Ok(code)
}
