use crate::handler::config::Config;
use crate::handler::error::{Result, WapiError};
use crate::handler::traits::ApiEndpoint;
use reqwest::{Client as ReqwestClient, Method, RequestBuilder, header};
use std::time::{Duration, Instant};
use tracing::{instrument, trace};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const APP_USER_AGENT: &str = concat!("wapievors/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone)]
pub struct Client {
    pub config: Config,
    http: ReqwestClient,
}

impl Client {
    pub fn new(config: Config) -> Result<Self> {
        config.validate().map_err(WapiError::Config)?;
        let mut default_headers = header::HeaderMap::new();
        default_headers.insert("apikey", config.api_key.parse().unwrap());

        let http = ReqwestClient::builder()
            .default_headers(default_headers)
            .timeout(DEFAULT_TIMEOUT)
            .user_agent(APP_USER_AGENT)
            .tcp_keepalive(Duration::from_secs(60))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()?;
        Ok(Self { config, http })
    }

    pub fn from_env() -> Result<Self> {
        let config = crate::handler::env::load_config_from_env()?;
        Self::new(config)
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = format!("{}{}", self.config.base_url, path);
        self.http.request(method, url)
    }

    #[instrument(skip(self, req), fields(method = %req.try_clone().and_then(|r| r.build().ok()).map(|r| r.method().clone()).unwrap_or(Method::GET)))]
    pub async fn execute<T: serde::de::DeserializeOwned>(&self, req: RequestBuilder) -> Result<T> {
        let req = req.build().map_err(|e| WapiError::Http(e.into()))?;
        let method = req.method().clone();
        let url = req.url().clone();
        let start = Instant::now();

        trace!(?req, "→ Outgoing request");
        let response = self.http.execute(req).await?;
        let elapsed = start.elapsed();
        let status = response.status();
        trace!(?status, ?elapsed, ?response, "← Incoming response");

        let full_body = response.text().await?;
        if !status.is_success() {
            let err_msg = serde_json::from_str::<crate::handler::types::ErrorResponse>(&full_body)
                .map(|e| e.error)
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(WapiError::Api {
                status: status.as_u16(),
                method: method.to_string(),
                url: url.to_string(),
                message: err_msg,
                body: Some(full_body),
            });
        }

        if let Ok(api_resp) =
            serde_json::from_str::<crate::handler::types::ApiResponse<T>>(&full_body)
        {
            return Ok(api_resp.data);
        }
        serde_json::from_str::<T>(&full_body)
            .map_err(|e| WapiError::ResponseFormat(format!("{}", e)))
    }

    pub async fn execute_trait<E: ApiEndpoint>(&self, endpoint: &E) -> Result<E::Response> {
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
    pub async fn post<T: serde::de::DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.execute(self.request(Method::POST, path).json(body))
            .await
    }
    pub async fn put<T: serde::de::DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.execute(self.request(Method::PUT, path).json(body))
            .await
    }
    pub async fn delete<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.execute(self.request(Method::DELETE, path)).await
    }
}
