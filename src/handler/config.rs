use crate::handler::error::{Result, WapiError};
use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub base_url: String,
    pub api_key: String,
    pub timeout_secs: u64,
}

impl Config {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            timeout_secs: 30,
        }
    }

    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    pub fn validate(&self) -> Result<()> {
        if self.base_url.is_empty() {
            return Err(WapiError::Config("Base URL cannot be empty".into()));
        }
        if self.api_key.is_empty() {
            return Err(WapiError::Config("API key cannot be empty".into()));
        }
        if !self.base_url.starts_with("http://") && !self.base_url.starts_with("https://") {
            return Err(WapiError::Config(
                "Base URL must start with http:// or https://".into(),
            ));
        }
        if self.timeout_secs == 0 {
            return Err(WapiError::Config(
                "Timeout must be at least 1 second".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn normalized_base_url(&self) -> String {
        self.base_url.trim_end_matches('/').to_string()
    }
}

pub fn from_env() -> Result<Config> {
    let _ = dotenvy::dotenv();

    let base_url = env::var("EVOLUTION_BASE_URL")
        .or_else(|_| env::var("WAPI_BASE_URL"))
        .map_err(|_| WapiError::Config("EVOLUTION_BASE_URL or WAPI_BASE_URL not set".into()))?;

    let api_key = env::var("EVOLUTION_API_KEY")
        .or_else(|_| env::var("WAPI_API_KEY"))
        .map_err(|_| WapiError::Config("EVOLUTION_API_KEY or WAPI_API_KEY not set".into()))?;

    let timeout = env::var("EVOLUTION_TIMEOUT")
        .or_else(|_| env::var("WAPI_TIMEOUT"))
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(30);

    let mut config = Config::new(base_url, api_key);
    config.timeout_secs = timeout;
    config.validate()?;
    Ok(config)
}
