use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct DeleteInstanceRequest {
    pub instance: String,
}

impl DeleteInstanceRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
        }
    }

    pub fn builder(instance: impl Into<String>) -> DeleteInstanceRequestBuilder {
        DeleteInstanceRequestBuilder::new(instance)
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
pub struct DeleteInstanceRequestBuilder {
    instance: Option<String>,
}

impl DeleteInstanceRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
        }
    }

    pub fn build(self) -> DeleteInstanceRequest {
        DeleteInstanceRequest {
            instance: self.instance.expect("instance name is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteInstanceResponse {
    pub status: String,
    pub error: bool,
    pub response: DeleteResponseData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteResponseData {
    pub message: String,
}

pub struct DeleteInstance {
    pub request: DeleteInstanceRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for DeleteInstance {
    type Request = ();
    type Response = DeleteInstanceResponse;

    fn method(&self) -> Method {
        Method::DELETE
    }

    fn path(&self) -> String {
        format!("/instance/delete/{}", self.request.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn delete_instance(
    client: &Client,
    request: &DeleteInstanceRequest,
) -> Result<DeleteInstanceResponse> {
    request.validate()?;
    client
        .execute_endpoint(&DeleteInstance {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn delete_instance(
        &self,
        request: &DeleteInstanceRequest,
    ) -> Result<DeleteInstanceResponse> {
        delete_instance(self, request).await
    }
}
