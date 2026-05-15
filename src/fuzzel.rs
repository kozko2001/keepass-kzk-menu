use std::io::Write;
use std::process::{Command, Stdio};

pub fn prompt_password() -> Result<String, Box<dyn std::error::Error>> {
    let mut child = Command::new("fuzzel")
        .args(["--dmenu", "--password", "--prompt", "Master password: "])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch fuzzel: {}", e))?;

    drop(child.stdin.take());

    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err("Cancelled".into());
    }

    let password = String::from_utf8(output.stdout)?;
    Ok(password.trim_end_matches('\n').to_string())
}

pub fn pick(lines: &[String], prompt: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let mut child = Command::new("fuzzel")
        .args(["--dmenu", "--width=800", "--prompt", prompt])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch fuzzel: {}", e))?;

    {
        let stdin = child.stdin.as_mut().ok_or("Failed to open fuzzel stdin")?;
        for line in lines {
            writeln!(stdin, "{}", line)?;
        }
    }

    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Ok(None);
    }

    let selection = String::from_utf8(output.stdout)?;
    let selection = selection.trim_end_matches('\n').to_string();
    Ok(if selection.is_empty() { None } else { Some(selection) })
}
