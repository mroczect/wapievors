use thiserror::Error;

#[derive(Error, Debug)]
pub enum WapiError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Failed to parse JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("API error {status} {method} {url}: {message}")]
    Api {
        status: u16,
        method: String,
        url: String,
        message: String,
        body: Option<String>,
    },

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Timeout")]
    Timeout,

    #[error("Unexpected response format: {0}")]
    ResponseFormat(String),
}

pub type Result<T> = std::result::Result<T, WapiError>;
