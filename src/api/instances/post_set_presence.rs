use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    Available,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetPresenceRequest {
    pub presence: Presence,
}

impl SetPresenceRequest {
    pub fn new(presence: Presence) -> Self {
        Self { presence }
    }

    pub fn builder(presence: Presence) -> SetPresenceRequestBuilder {
        SetPresenceRequestBuilder::new(presence)
    }

    pub fn validate(&self) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SetPresenceRequestBuilder {
    instance: Option<String>,
    presence: Option<Presence>,
}

impl SetPresenceRequestBuilder {
    fn new(presence: Presence) -> Self {
        Self {
            presence: Some(presence),
            ..Default::default()
        }
    }

    pub fn instance(mut self, instance: impl Into<String>) -> Self {
        self.instance = Some(instance.into());
        self
    }

    pub fn build(self) -> (String, SetPresenceRequest) {
        let instance = self.instance.expect("instance name is required");
        let presence = self.presence.expect("presence is required");
        (instance, SetPresenceRequest { presence })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SetPresenceResponse {}

pub struct SetPresence {
    pub instance: String,
    pub body: SetPresenceRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SetPresence {
    type Request = SetPresenceRequest;
    type Response = SetPresenceResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/instance/setPresence/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn set_presence(
    client: &Client,
    instance: impl Into<String>,
    request: &SetPresenceRequest,
) -> Result<SetPresenceResponse> {
    let instance = instance.into();
    if instance.is_empty() {
        return Err(WapiError::InvalidParameter(
            "instance name cannot be empty".into(),
        ));
    }
    if !instance
        .chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    {
        return Err(WapiError::InvalidParameter(
            "instance name can only contain alphanumeric characters, hyphens, and underscores"
                .into(),
        ));
    }
    request.validate()?;
    client
        .execute_endpoint(&SetPresence {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn set_presence(
        &self,
        instance: impl Into<String>,
        request: &SetPresenceRequest,
    ) -> Result<SetPresenceResponse> {
        set_presence(self, instance, request).await
    }
}
