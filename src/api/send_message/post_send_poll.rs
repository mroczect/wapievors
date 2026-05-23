use super::post_send_plain_text::{MessageKey, QuotedMessage};
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendPollRequest {
    pub number: String,
    pub name: String,
    pub selectable_count: u32,
    pub values: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_preview: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions_every_one: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentioned: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub quoted: Option<QuotedMessage>,
}

impl SendPollRequest {
    pub fn builder() -> SendPollRequestBuilder {
        SendPollRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.number.trim().is_empty() {
            return Err(WapiError::InvalidParameter("number cannot be empty".into()));
        }
        let trimmed = self.number.trim_start_matches('+');
        if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
            return Err(WapiError::InvalidParameter(
                "number must contain only digits and an optional leading '+'".into(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(WapiError::InvalidParameter("name cannot be empty".into()));
        }
        if self.values.is_empty() {
            return Err(WapiError::InvalidParameter(
                "values must contain at least one option".into(),
            ));
        }
        if self.selectable_count == 0 || self.selectable_count as usize > self.values.len() {
            return Err(WapiError::InvalidParameter(
                "selectableCount must be between 1 and the number of values".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendPollRequestBuilder {
    number: Option<String>,
    name: Option<String>,
    selectable_count: Option<u32>,
    values: Vec<String>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendPollRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn selectable_count(mut self, count: u32) -> Self {
        self.selectable_count = Some(count);
        self
    }
    pub fn add_value(mut self, value: impl Into<String>) -> Self {
        self.values.push(value.into());
        self
    }
    pub fn values(mut self, values: Vec<String>) -> Self {
        self.values = values;
        self
    }
    pub fn delay(mut self, delay: u64) -> Self {
        self.delay = Some(delay);
        self
    }
    pub fn link_preview(mut self, enabled: bool) -> Self {
        self.link_preview = Some(enabled);
        self
    }
    pub fn mentions_every_one(mut self, enabled: bool) -> Self {
        self.mentions_every_one = Some(enabled);
        self
    }
    pub fn mentioned(mut self, numbers: Vec<String>) -> Self {
        self.mentioned = Some(numbers);
        self
    }
    pub fn quoted(mut self, quoted: QuotedMessage) -> Self {
        self.quoted = Some(quoted);
        self
    }

    pub fn build(self) -> Result<SendPollRequest> {
        Ok(SendPollRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            name: self
                .name
                .ok_or_else(|| WapiError::InvalidParameter("name is required".into()))?,
            selectable_count: self
                .selectable_count
                .ok_or_else(|| WapiError::InvalidParameter("selectableCount is required".into()))?,
            values: self.values,
            delay: self.delay,
            link_preview: self.link_preview,
            mentions_every_one: self.mentions_every_one,
            mentioned: self.mentioned,
            quoted: self.quoted,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollOption {
    pub option_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollCreationMessage {
    pub name: String,
    pub options: Vec<PollOption>,
    pub selectable_options_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageContextInfo {
    pub message_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub message_context_info: MessageContextInfo,
    pub poll_creation_message: PollCreationMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendPollResponse {
    pub key: MessageKey,
    pub message: MessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendPoll {
    pub instance: String,
    pub body: SendPollRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendPoll {
    type Request = SendPollRequest;
    type Response = SendPollResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendPoll/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_poll(
    client: &Client,
    instance: impl Into<String>,
    request: &SendPollRequest,
) -> Result<SendPollResponse> {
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
        .execute_endpoint(&SendPoll {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_poll(
        &self,
        instance: impl Into<String>,
        request: &SendPollRequest,
    ) -> Result<SendPollResponse> {
        send_poll(self, instance, request).await
    }
}
