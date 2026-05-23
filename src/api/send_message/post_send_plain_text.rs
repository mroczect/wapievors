use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendPlainTextRequest {
    pub number: String,

    pub text: String,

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedMessage {
    pub key: QuotedKey,
    pub message: QuotedContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedKey {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotedContent {
    pub conversation: String,
}

impl SendPlainTextRequest {
    pub fn builder() -> SendPlainTextRequestBuilder {
        SendPlainTextRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.number.is_empty() {
            return Err(WapiError::InvalidParameter("number cannot be empty".into()));
        }
        if self.text.is_empty() {
            return Err(WapiError::InvalidParameter("text cannot be empty".into()));
        }

        let trimmed = self.number.trim_start_matches('+');
        if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
            return Err(WapiError::InvalidParameter(
                "number must contain only digits and an optional leading '+'".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendPlainTextRequestBuilder {
    number: Option<String>,
    text: Option<String>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendPlainTextRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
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

    pub fn build(self) -> Result<SendPlainTextRequest> {
        Ok(SendPlainTextRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            text: self
                .text
                .ok_or_else(|| WapiError::InvalidParameter("text is required".into()))?,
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
pub struct SendTextResponse {
    pub key: MessageKey,
    pub message: MessageContent,
    pub message_timestamp: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageKey {
    pub remote_jid: String,
    pub from_me: bool,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageContent {
    pub extended_text_message: ExtendedTextMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtendedTextMessage {
    pub text: String,
}

pub struct SendText {
    pub instance: String,
    pub body: SendPlainTextRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendText {
    type Request = SendPlainTextRequest;
    type Response = SendTextResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendText/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_text(
    client: &Client,
    instance: impl Into<String>,
    request: &SendPlainTextRequest,
) -> Result<SendTextResponse> {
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
        .execute_endpoint(&SendText {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_text(
        &self,
        instance: impl Into<String>,
        request: &SendPlainTextRequest,
    ) -> Result<SendTextResponse> {
        send_text(self, instance, request).await
    }
}
