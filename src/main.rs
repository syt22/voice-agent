mod stt;
mod llm;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {

    dotenvy::dotenv().ok();
    
    let audio_path = "audio.mp3";

    // 1. 语音转文字
    let text = stt::speech_to_text(audio_path)?;

    println!("识别结果：{}", text);

    // 2. 送入 AI
    let answer = llm::ask_ai(&text).await?;

    println!("\nAI 回复：\n{}", answer);

    Ok(())
}