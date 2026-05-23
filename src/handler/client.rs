use crate::handler::config::Config;
use crate::handler::error::{Result, WapiError};
use crate::handler::traits::AsyncEndpoint;
use reqwest::{Client as ReqwestClient, Method, RequestBuilder};
use std::time::Duration;
use tracing::{instrument, trace};

const APP_USER_AGENT: &str = concat!("wapievors/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone)]
pub struct Client {
    config: Config,
    http: ReqwestClient,
}

impl Client {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        let mut default_headers = reqwest::header::HeaderMap::new();
        default_headers.insert(
            "apikey",
            config
                .api_key
                .parse()
                .map_err(|_| WapiError::Config("Invalid API key header".into()))?,
        );
        let timeout = Duration::from_secs(config.timeout_secs);

        let http = ReqwestClient::builder()
            .default_headers(default_headers)
            .timeout(timeout)
            .user_agent(APP_USER_AGENT)
            .tcp_keepalive(Duration::from_secs(60))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .map_err(WapiError::Http)?;

        Ok(Self { config, http })
    }

    pub fn from_env() -> Result<Self> {
        let config = crate::handler::config::from_env()?;
        Self::new(config)
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub(crate) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let base = self.config.normalized_base_url();
        let url = format!("{}{}", base, path);
        self.http.request(method, url)
    }

    #[instrument(skip(self, req), fields(method = %req.try_clone().and_then(|r| r.build().ok()).map(|r| r.method().clone()).unwrap_or(Method::GET)))]
    pub async fn execute<T: serde::de::DeserializeOwned>(&self, req: RequestBuilder) -> Result<T> {
        let req = req.build().map_err(|e| WapiError::Http(e.into()))?;
        let method = req.method().clone();
        let url = req.url().clone();

        trace!(?req, "→ Sending request");
        let response = self.http.execute(req).await?;
        let status = response.status();
        let full_body = response.text().await?;

        trace!(?status, body = ?full_body, "← Received response");

        if !status.is_success() {
            let err_msg =
                match serde_json::from_str::<crate::handler::types::ErrorResponse>(&full_body) {
                    Ok(err) => err.error,
                    Err(_) => serde_json::from_str::<serde_json::Value>(&full_body)
                        .ok()
                        .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
                        .unwrap_or_else(|| "Unknown error".into()),
                };

            let error = match status.as_u16() {
                401 => WapiError::Unauthorized(err_msg),
                429 => WapiError::RateLimited,
                404 => WapiError::NotFound(err_msg),
                _ => WapiError::Api {
                    status: status.as_u16(),
                    method: method.to_string(),
                    url: url.to_string(),
                    message: err_msg,
                    body: Some(full_body),
                },
            };
            return Err(error);
        }

        if let Ok(api_resp) =
            serde_json::from_str::<crate::handler::types::ApiResponse<T>>(&full_body)
        {
            return Ok(api_resp.data);
        }

        serde_json::from_str::<T>(&full_body)
            .map_err(|e| WapiError::ResponseFormat(format!("{}", e)))
    }

    pub async fn execute_endpoint<E: AsyncEndpoint>(&self, endpoint: &E) -> Result<E::Response> {
        let method = endpoint.method();
        let path = endpoint.path();
        let mut req = self.request(method, &path);
        if let Some(body) = endpoint.body() {
            req = req.json(body);
        }
        self.execute(req).await
    }

    pub async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.execute(self.request(Method::GET, path)).await
    }

    pub async fn post<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
        B: serde::Serialize + ?Sized,
    {
        self.execute(self.request(Method::POST, path).json(body))
            .await
    }

    pub async fn put<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
        B: serde::Serialize + ?Sized,
    {
        self.execute(self.request(Method::PUT, path).json(body))
            .await
    }

    pub async fn delete<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.execute(self.request(Method::DELETE, path)).await
    }
}
