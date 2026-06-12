use reqwest::Client;
use serde_json::Value;

#[derive(Clone)]
pub struct Config {
    pub api_url: String,
    pub model: String,
    pub api_key: String,
}

impl Config {
    pub async fn call(&self, client: &Client, body: &Value) -> Result<String, String> {
        let url = format!(
            "{}/chat/completions",
            self.api_url.trim_end_matches('/')
        );

        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            reqwest::header::HeaderValue::from_str(&format!("Bearer {}", self.api_key))
                .map_err(|e| format!("Failed to create auth header: {}", e))?,
        );
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            reqwest::header::HeaderValue::from_static("application/json"),
        );

        let messages = build_messages(body);

        if messages.is_empty() {
            return Err("No valid messages to send".to_string());
        }

        let request_body = serde_json::json!({
            "model": self.model,
            "messages": messages,
            "thinking": { "type": "disabled" }
        });

        let response = client
            .post(&url)
            .headers(headers)
            .json(&request_body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("AI API error {}: {}", status, body));
        }

        let api_response: Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        if let Some(error) = api_response.get("error") {
            let msg = error.get("message").and_then(|m| m.as_str()).unwrap_or("Unknown error");
            return Err(format!("AI error: {}", msg));
        }

        api_response
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .ok_or_else(|| "No text in response".to_string())
    }
}

fn build_messages(body: &Value) -> Vec<Value> {
    let contents = body.get("contents").and_then(|c| c.as_array());
    let mut messages = Vec::new();

    if let Some(arr) = contents {
        let mut skipped_first = false;
        for item in arr {
            if !skipped_first {
                skipped_first = true;
                if let Some(parts) = item.get("parts").and_then(|p| p.as_array()) {
                    let text = parts.iter().filter_map(|p| p.get("text").and_then(|t| t.as_str())).collect::<Vec<_>>().join("");
                    if !text.is_empty() {
                        messages.push(serde_json::json!({ "role": "user", "content": text }));
                    }
                }
                continue;
            }
            let parts = match item.get("parts").and_then(|p| p.as_array()) {
                Some(p) => p,
                None => continue,
            };
            let text = parts.iter().filter_map(|p| p.get("text").and_then(|t| t.as_str())).collect::<Vec<_>>().join("");
            if text.is_empty() {
                continue;
            }
            let role = item.get("role").and_then(|r| r.as_str()).unwrap_or("user");
            messages.push(serde_json::json!({
                "role": if role == "model" { "assistant" } else { role },
                "content": text
            }));
        }
    }

    messages
}