use thiserror::Error;

#[derive(Error, Debug)]
pub enum WapiError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("API error [{status}] {method} {url}: {message}")]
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

    #[error("Request timed out")]
    Timeout,

    #[error("Unexpected response format: {0}")]
    ResponseFormat(String),

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Rate limited, try again later")]
    RateLimited,

    #[error("Authentication failed: {0}")]
    Unauthorized(String),
}

pub type Result<T> = std::result::Result<T, WapiError>;

impl WapiError {
    pub fn is_config_error(&self) -> bool {
        matches!(self, Self::Config(_))
    }

    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Http(_) | Self::Timeout | Self::RateLimited)
    }
}
