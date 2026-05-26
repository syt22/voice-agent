use std::process::Command;
use anyhow::Result;

pub fn speech_to_text(audio_path: &str) -> Result<String> {

    let output = Command::new("python3")
        .arg("speech_to_text.py")
        .arg(audio_path)
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Python执行失败: {}", err);
    }

    let text = String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_string();

    Ok(text)
}