use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WebhookEvent {
    ApplicationStartup,
    QrcodeUpdated,
    MessagesSet,
    MessagesUpsert,
    MessagesUpdate,
    MessagesDelete,
    SendMessage,
    ContactsSet,
    ContactsUpsert,
    ContactsUpdate,
    PresenceUpdate,
    ChatsSet,
    ChatsUpsert,
    ChatsUpdate,
    ChatsDelete,
    GroupsUpsert,
    GroupUpdate,
    GroupParticipantsUpdate,
    ConnectionUpdate,
    Call,
    NewJwtToken,
    TypebotStart,
    TypebotChangeStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetWebhookRequest {
    pub enabled: bool,
    pub url: String,
    #[serde(rename = "webhookByEvents")]
    pub webhook_by_events: bool,
    #[serde(rename = "webhookBase64")]
    pub webhook_base64: bool,
    pub events: Vec<WebhookEvent>,
}

impl SetWebhookRequest {
    pub fn builder() -> SetWebhookRequestBuilder {
        SetWebhookRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.url.is_empty() {
            return Err(WapiError::InvalidParameter("url cannot be empty".into()));
        }
        if !self.url.starts_with("http://") && !self.url.starts_with("https://") {
            return Err(WapiError::InvalidParameter(
                "url must start with http:// or https://".into(),
            ));
        }
        if self.events.is_empty() {
            return Err(WapiError::InvalidParameter(
                "events must contain at least one event".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SetWebhookRequestBuilder {
    enabled: Option<bool>,
    url: Option<String>,
    webhook_by_events: Option<bool>,
    webhook_base64: Option<bool>,
    events: Vec<WebhookEvent>,
}

impl SetWebhookRequestBuilder {
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn webhook_by_events(mut self, value: bool) -> Self {
        self.webhook_by_events = Some(value);
        self
    }

    pub fn webhook_base64(mut self, value: bool) -> Self {
        self.webhook_base64 = Some(value);
        self
    }

    pub fn events(mut self, events: Vec<WebhookEvent>) -> Self {
        self.events = events;
        self
    }

    pub fn add_event(mut self, event: WebhookEvent) -> Self {
        self.events.push(event);
        self
    }

    pub fn build(self) -> SetWebhookRequest {
        SetWebhookRequest {
            enabled: self.enabled.expect("enabled is required"),
            url: self.url.expect("url is required"),
            webhook_by_events: self
                .webhook_by_events
                .expect("webhook_by_events is required"),
            webhook_base64: self.webhook_base64.expect("webhook_base64 is required"),
            events: self.events,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetWebhookResponse {
    pub webhook: WebhookConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookConfig {
    pub instance_name: String,
    pub webhook: WebhookDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDetail {
    pub url: String,
    pub events: Vec<String>,
    pub enabled: bool,
}

pub struct SetWebhook {
    pub instance: String,
    pub body: SetWebhookRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SetWebhook {
    type Request = SetWebhookRequest;
    type Response = SetWebhookResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/webhook/set/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn set_webhook(
    client: &Client,
    instance: impl Into<String>,
    request: &SetWebhookRequest,
) -> Result<SetWebhookResponse> {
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
        .execute_endpoint(&SetWebhook {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn set_webhook(
        &self,
        instance: impl Into<String>,
        request: &SetWebhookRequest,
    ) -> Result<SetWebhookResponse> {
        set_webhook(self, instance, request).await
    }
}
