use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct FindWebhookRequest {
    pub instance: String,
}

impl FindWebhookRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
        }
    }

    pub fn builder(instance: impl Into<String>) -> FindWebhookRequestBuilder {
        FindWebhookRequestBuilder::new(instance)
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
pub struct FindWebhookRequestBuilder {
    instance: Option<String>,
}

impl FindWebhookRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
        }
    }

    pub fn build(self) -> FindWebhookRequest {
        FindWebhookRequest {
            instance: self.instance.expect("instance name is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindWebhookResponse {
    pub enabled: bool,
    pub url: String,
    pub events: Vec<String>,
}

pub struct FindWebhook {
    pub request: FindWebhookRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for FindWebhook {
    type Request = ();
    type Response = FindWebhookResponse;

    fn method(&self) -> Method {
        Method::GET
    }

    fn path(&self) -> String {
        format!("/webhook/find/{}", self.request.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn find_webhook(
    client: &Client,
    request: &FindWebhookRequest,
) -> Result<FindWebhookResponse> {
    request.validate()?;
    client
        .execute_endpoint(&FindWebhook {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn find_webhook(&self, request: &FindWebhookRequest) -> Result<FindWebhookResponse> {
        find_webhook(self, request).await
    }
}
