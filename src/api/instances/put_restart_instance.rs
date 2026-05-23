use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct RestartInstanceRequest {
    pub instance: String,
}

impl RestartInstanceRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
        }
    }

    pub fn builder(instance: impl Into<String>) -> RestartInstanceRequestBuilder {
        RestartInstanceRequestBuilder::new(instance)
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
pub struct RestartInstanceRequestBuilder {
    instance: Option<String>,
}

impl RestartInstanceRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
        }
    }

    pub fn build(self) -> RestartInstanceRequest {
        RestartInstanceRequest {
            instance: self.instance.expect("instance name is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartedInstance {
    pub instance_name: String,

    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartInstanceResponse {
    pub instance: RestartedInstance,
}

pub struct RestartInstance {
    pub request: RestartInstanceRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for RestartInstance {
    type Request = ();
    type Response = RestartInstanceResponse;

    fn method(&self) -> Method {
        Method::PUT
    }

    fn path(&self) -> String {
        format!("/instance/restart/{}", self.request.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn restart_instance(
    client: &Client,
    request: &RestartInstanceRequest,
) -> Result<RestartInstanceResponse> {
    request.validate()?;
    client
        .execute_endpoint(&RestartInstance {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn restart_instance(
        &self,
        request: &RestartInstanceRequest,
    ) -> Result<RestartInstanceResponse> {
        restart_instance(self, request).await
    }
}
