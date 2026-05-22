use crate::handler::config::Config;
use crate::handler::error::{Result, WapiError};
use std::env;

pub fn load_config_from_env() -> Result<Config> {
    let _ = dotenvy::dotenv();
    let base_url = env::var("EVOLUTION_BASE_URL")
        .or_else(|_| env::var("WAPI_BASE_URL"))
        .map_err(|_| {
            WapiError::Config("EVOLUTION_BASE_URL atau WAPI_BASE_URL harus di-set".into())
        })?;
    let api_key = env::var("EVOLUTION_API_KEY")
        .or_else(|_| env::var("WAPI_API_KEY"))
        .map_err(|_| {
            WapiError::Config("EVOLUTION_API_KEY atau WAPI_API_KEY harus di-set".into())
        })?;

    Config::new(&base_url, &api_key)
        .validate()
        .map_err(WapiError::Config)?;
    Ok(Config::new(base_url, &api_key))
}
