use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct LogoutInstanceRequest {
    pub instance: String,
}

impl LogoutInstanceRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
        }
    }

    pub fn builder(instance: impl Into<String>) -> LogoutInstanceRequestBuilder {
        LogoutInstanceRequestBuilder::new(instance)
    }

    pub fn validate(&self) -> Result<()> {
        if self.instance.is_empty() {
            return Err(WapiError::InvalidParameter(
                "instance name cannot be empty".into(),
            ));
        }

        if !self
            .instance
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return Err(WapiError::InvalidParameter(
                "instance name can only contain alphanumeric characters, hyphens, and underscores"
                    .into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct LogoutInstanceRequestBuilder {
    instance: Option<String>,
}

impl LogoutInstanceRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
        }
    }

    pub fn build(self) -> LogoutInstanceRequest {
        LogoutInstanceRequest {
            instance: self.instance.expect("instance name is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutInstanceResponse {
    pub success: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LogoutResponse {
    Simple {
        success: bool,
        message: Option<String>,
    },

    WithInstance {
        instance: LogoutInstanceDetail,
    },

    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutInstanceDetail {
    pub instance_name: String,
    pub state: String,
}

pub struct LogoutInstance {
    pub request: LogoutInstanceRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for LogoutInstance {
    type Request = ();
    type Response = LogoutResponse;

    fn method(&self) -> Method {
        Method::DELETE
    }

    fn path(&self) -> String {
        format!("/instance/logout/{}", self.request.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn logout_instance(
    client: &Client,
    request: &LogoutInstanceRequest,
) -> Result<LogoutResponse> {
    request.validate()?;
    client
        .execute_endpoint(&LogoutInstance {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn logout_instance(&self, request: &LogoutInstanceRequest) -> Result<LogoutResponse> {
        logout_instance(self, request).await
    }
}
