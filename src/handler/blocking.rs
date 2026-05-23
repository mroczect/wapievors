mod blocking_client {
    use crate::handler::config::Config;
    use crate::handler::error::{Result, WapiError};
    use crate::handler::traits::BlockingEndpoint;
    use reqwest::blocking::Client as ReqwestClient;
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
                .tcp_keepalive(Some(Duration::from_secs(60)))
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

        fn request(
            &self,
            method: reqwest::Method,
            path: &str,
        ) -> reqwest::blocking::RequestBuilder {
            let base = self.config.normalized_base_url();
            let url = format!("{}{}", base, path);
            self.http.request(method, url)
        }

        #[instrument(skip(self, req))]
        fn execute<T: serde::de::DeserializeOwned>(
            &self,
            req: reqwest::blocking::RequestBuilder,
        ) -> Result<T> {
            let request = req.build().map_err(|e| WapiError::Http(e.into()))?;
            let method = request.method().clone();
            let url = request.url().clone();

            trace!(?request, "→ Sending request");
            let response = self.http.execute(request)?;
            let status = response.status();
            let full_body = response.text()?;

            trace!(?status, body = ?full_body, "← Received response");

            if !status.is_success() {
                let err_msg = match serde_json::from_str::<crate::handler::types::ErrorResponse>(
                    &full_body,
                ) {
                    Ok(err) => err.error,
                    Err(_) => "Unknown error".into(),
                };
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

        pub fn execute_endpoint<E: BlockingEndpoint>(&self, endpoint: &E) -> Result<E::Response> {
            let method = endpoint.method();
            let path = endpoint.path();
            let mut req = self.request(method, &path);
            if let Some(body) = endpoint.body() {
                req = req.json(body);
            }
            self.execute(req)
        }

        pub fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
            self.execute(self.request(reqwest::Method::GET, path))
        }

        pub fn post<T, B>(&self, path: &str, body: &B) -> Result<T>
        where
            T: serde::de::DeserializeOwned,
            B: serde::Serialize + ?Sized,
        {
            self.execute(self.request(reqwest::Method::POST, path).json(body))
        }

        pub fn put<T, B>(&self, path: &str, body: &B) -> Result<T>
        where
            T: serde::de::DeserializeOwned,
            B: serde::Serialize + ?Sized,
        {
            self.execute(self.request(reqwest::Method::PUT, path).json(body))
        }

        pub fn delete<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
            self.execute(self.request(reqwest::Method::DELETE, path))
        }
    }
}
pub use blocking_client::Client;
