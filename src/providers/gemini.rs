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
            "{}/{}/:generateContent?key={}",
            self.api_url.trim_end_matches('/'),
            self.model,
            self.api_key
        );

        let response = client
            .post(&url)
            .json(body)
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
            .pointer("/candidates/0/content/parts/0/text")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .ok_or_else(|| "No text in response".to_string())
    }
}