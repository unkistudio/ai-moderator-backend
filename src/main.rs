use axum::{extract::DefaultBodyLimit, extract::State, http::StatusCode, routing::post, Json, Router};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env::var;
use std::time::Duration;
use tower_http::cors::CorsLayer;

mod providers;

#[derive(Debug, Deserialize)]
pub struct ModerateRequest {
    text: Option<String>,
    image: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ModerateResponse {
    pub safe: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GenerateRequest {
    pub messages: Vec<Message>,
    pub system: Option<String>,
    pub image: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct GenerateResponse {
    pub text: String,
}

#[derive(Clone)]
pub struct AppState {
    client: Client,
    provider: providers::AiProvider,
    moderation_prompt: String,
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl ApiError {
    fn new(code: &str, message: &str) -> Self {
        Self { code: code.to_string(), message: message.to_string(), details: None }
    }

    fn with_details(code: &str, message: &str, details: &str) -> Self {
        Self { code: code.to_string(), message: message.to_string(), details: Some(details.to_string()) }
    }
}

type AppResult<T> = Result<Json<T>, (StatusCode, Json<ApiError>)>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();

    let api_url = var("AI_API_URL").expect("AI_API_URL must be set");
    let model = var("AI_MODEL").expect("AI_MODEL must be set");
    let api_key = var("AI_API_KEY").expect("AI_API_KEY must be set");
    let moderation_prompt = var("AI_MODERATION_PROMPT").expect("AI_MODERATION_PROMPT must be set");

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client");

    let state = AppState {
        client,
        provider: providers::create(&api_url, &model, &api_key),
        moderation_prompt,
    };

    let app = Router::new()
        .route("/moderation", post(create_moderation))
        .route("/generation", post(create_generation))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .with_state(state);

    let port: u16 = var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    println!("Server running on http://0.0.0.0:{}", port);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn create_moderation(
    State(state): State<AppState>,
    Json(payload): Json<ModerateRequest>,
) -> AppResult<ModerateResponse> {
    if payload.text.is_none() && payload.image.is_none() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError::new("INVALID_REQUEST", "At least one of 'text' or 'image' must be provided")),
        ));
    }

    let request_body = providers::build_moderate_body(
        &state.moderation_prompt,
        payload.text.as_deref(),
        payload.image.as_deref(),
    );

    let text = state.provider.call(&state.client, &request_body).await
        .map_err(|e| (StatusCode::BAD_GATEWAY, Json(ApiError::with_details("UPSTREAM_ERROR", "AI provider request failed", &e))))?;

    let (safe, reason) = if text.trim().to_lowercase() == "true" {
        (true, None)
    } else {
        (false, Some(text.trim().to_string()))
    };

    Ok(Json(ModerateResponse { safe, reason }))
}

async fn create_generation(
    State(state): State<AppState>,
    Json(payload): Json<GenerateRequest>,
) -> AppResult<GenerateResponse> {
    if payload.messages.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError::new("INVALID_REQUEST", "'messages' array must not be empty")),
        ));
    }

    let request_body = providers::build_generate_body(
        payload.system.as_deref(),
        &payload.messages,
        payload.image.as_deref(),
    );

    let text = state.provider.call(&state.client, &request_body).await
        .map_err(|e| (StatusCode::BAD_GATEWAY, Json(ApiError::with_details("UPSTREAM_ERROR", "AI provider request failed", &e))))?;

    Ok(Json(GenerateResponse { text }))
}
