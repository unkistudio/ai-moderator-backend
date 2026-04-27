use reqwest::Client;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
}

#[derive(Clone)]
pub enum AiProvider {
    Gemini(gemini::Config),
    OpenRouter(openrouter::Config),
}

pub mod gemini;
pub mod openrouter;

pub fn create(api_url: &str, model: &str, api_key: &str) -> AiProvider {
    let lower = api_url.to_lowercase();
    if lower.contains("generativelanguage") || lower.contains("googleapis") || lower.contains("gemini") {
        AiProvider::Gemini(gemini::Config {
            api_url: api_url.to_string(),
            model: model.to_string(),
            api_key: api_key.to_string(),
        })
    } else {
        AiProvider::OpenRouter(openrouter::Config {
            api_url: api_url.to_string(),
            model: model.to_string(),
            api_key: api_key.to_string(),
        })
    }
}

impl AiProvider {
    pub async fn call(&self, client: &Client, body: &Value) -> Result<String, String> {
        match self {
            AiProvider::Gemini(cfg) => cfg.call(client, body).await,
            AiProvider::OpenRouter(cfg) => cfg.call(client, body).await,
        }
    }
}

pub fn build_moderate_body(prompt: &str, text: Option<&str>, image: Option<&str>) -> Value {
    serde_json::json!({
        "contents": [{"parts": build_parts(prompt, text, image)}],
        "generationConfig": {
            "temperature": 0.2,
            "maxOutputTokens": 512,
            "thinkingConfig": { "thinkingBudget": 0 }
        },
        "safetySettings": [
            {"category": "HARM_CATEGORY_HATE_SPEECH",       "threshold": "BLOCK_ONLY_HIGH"},
            {"category": "HARM_CATEGORY_HARASSMENT",         "threshold": "BLOCK_ONLY_HIGH"},
            {"category": "HARM_CATEGORY_SEXUALLY_EXPLICIT",  "threshold": "BLOCK_ONLY_HIGH"},
            {"category": "HARM_CATEGORY_DANGEROUS_CONTENT",  "threshold": "BLOCK_ONLY_HIGH"}
        ]
    })
}

pub fn build_generate_body(system: Option<&str>, messages: &[crate::Message], image: Option<&str>) -> Value {
    let mut contents = Vec::new();
    if let Some(sys) = system {
        contents.push(serde_json::json!({ "role": "system", "parts": [{"text": sys}] }));
    }
    for msg in messages {
        let role = if msg.role == "assistant" { "model" } else { "user" };
        let mut parts = vec![serde_json::json!({"text": &msg.content})];
        if let Some(img) = image {
            let (mime, data) = parse_data_uri(img);
            parts.push(serde_json::json!({"inlineData": { "mimeType": mime, "data": data }}));
        }
        contents.push(serde_json::json!({ "role": role, "parts": parts }));
    }
    serde_json::json!({
        "contents": contents,
        "generationConfig": { "temperature": 0.7, "maxOutputTokens": 2048 }
    })
}

fn build_parts(prompt: &str, text: Option<&str>, image: Option<&str>) -> Value {
    let mut parts = vec![serde_json::json!({"text": prompt})];
    if let Some(t) = text {
        parts.push(serde_json::json!({"text": t}));
    }
    if let Some(img) = image {
        let (mime, data) = parse_data_uri(img);
        parts.push(serde_json::json!({"inlineData": { "mimeType": mime, "data": data }}));
    }
    serde_json::json!(parts)
}

pub fn parse_data_uri(data_uri: &str) -> (String, String) {
    data_uri
        .strip_prefix("data:")
        .and_then(|s| s.split_once(';'))
        .map(|(mime, rest)| {
            let base64 = rest.strip_prefix("base64,").unwrap_or(rest);
            (mime.to_string(), base64.to_string())
        })
        .unwrap_or_else(|| ("image/png".to_string(), data_uri.to_string()))
}