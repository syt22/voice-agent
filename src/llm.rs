use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

pub async fn ask_ai(prompt: &str) -> Result<String> {

    // 读取 API Key
    let api_key = std::env::var("DEEPSEEK_API_KEY")?;

    let client = reqwest::Client::new();

    // 请求体
    let request_body = ChatRequest {
        model: "deepseek-v4-flash".to_string(),

        messages: vec![
            Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }
        ],
    };

    // 发送请求
    let response = client
        .post("https://api.deepseek.com/chat/completions")
        .bearer_auth(api_key)
        .json(&request_body)
        .send()
        .await?;

    // JSON 解析
    let response_json: ChatResponse = response.json().await?;

    // 提取 AI 回复
    let answer = response_json
        .choices
        .first()
        .unwrap()
        .message
        .content
        .clone();

    Ok(answer)
}