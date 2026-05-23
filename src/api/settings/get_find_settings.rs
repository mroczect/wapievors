use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct FindSettingsRequest {
    pub instance: String,
}

impl FindSettingsRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
        }
    }

    pub fn builder(instance: impl Into<String>) -> FindSettingsRequestBuilder {
        FindSettingsRequestBuilder::new(instance)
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
pub struct FindSettingsRequestBuilder {
    instance: Option<String>,
}

impl FindSettingsRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
        }
    }

    pub fn build(self) -> FindSettingsRequest {
        FindSettingsRequest {
            instance: self.instance.expect("instance name is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FindSettingsResponse {
    pub reject_call: bool,
    pub groups_ignore: bool,
    pub always_online: bool,
    pub read_messages: bool,
    pub read_status: bool,
    pub sync_full_history: bool,
}

pub struct FindSettings {
    pub request: FindSettingsRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for FindSettings {
    type Request = ();
    type Response = FindSettingsResponse;

    fn method(&self) -> Method {
        Method::GET
    }

    fn path(&self) -> String {
        format!("/settings/find/{}", self.request.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn find_settings(
    client: &Client,
    request: &FindSettingsRequest,
) -> Result<FindSettingsResponse> {
    request.validate()?;
    client
        .execute_endpoint(&FindSettings {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn find_settings(
        &self,
        request: &FindSettingsRequest,
    ) -> Result<FindSettingsResponse> {
        find_settings(self, request).await
    }
}
