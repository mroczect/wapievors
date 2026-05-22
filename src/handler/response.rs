use crate::handler::error::{Result, WapiError};
use crate::handler::types::{ApiResponse, ErrorResponse};
use reqwest::Response;

pub async fn parse_response<T: serde::de::DeserializeOwned>(response: Response) -> Result<T> {
    let status = response.status();
    let full_body = response.text().await?;

    if status.is_success() {
        if let Ok(api) = serde_json::from_str::<ApiResponse<T>>(&full_body) {
            return Ok(api.data);
        }
        return serde_json::from_str::<T>(&full_body)
            .map_err(|e| WapiError::ResponseFormat(format!("Cannot deserialize success: {}", e)));
    }

    let err: ErrorResponse = serde_json::from_str(&full_body).unwrap_or_else(|_| ErrorResponse {
        status: status.as_u16() as i32,
        error: "Unknown error".into(),
        response: serde_json::Value::String(full_body.clone()),
    });

    Err(WapiError::Api {
        status: status.as_u16(),
        message: err.error,
        body: Some(serde_json::to_string(&err.response).unwrap_or_default()),
    })
}
