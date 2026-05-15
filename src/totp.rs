use totp_rs::TOTP;

pub fn generate(uri: &str) -> Result<String, Box<dyn std::error::Error>> {
    let totp =
        TOTP::from_url(uri).map_err(|e| format!("Invalid TOTP URI: {}", e))?;
    let code = totp
        .generate_current()
        .map_err(|e| format!("TOTP generation failed: {}", e))?;
    Ok(code)
}
