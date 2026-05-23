use super::post_send_plain_text::QuotedMessage;
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendStickerRequest {
    pub number: String,
    pub sticker: String,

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

impl SendStickerRequest {
    pub fn builder() -> SendStickerRequestBuilder {
        SendStickerRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.number.is_empty() {
            return Err(WapiError::InvalidParameter("number cannot be empty".into()));
        }
        let trimmed = self.number.trim_start_matches('+');
        if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
            return Err(WapiError::InvalidParameter(
                "number must contain only digits and an optional leading '+'".into(),
            ));
        }
        if self.sticker.is_empty() {
            return Err(WapiError::InvalidParameter(
                "sticker cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendStickerRequestBuilder {
    number: Option<String>,
    sticker: Option<String>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendStickerRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }
    pub fn sticker(mut self, sticker: impl Into<String>) -> Self {
        self.sticker = Some(sticker.into());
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

    pub fn build(self) -> Result<SendStickerRequest> {
        Ok(SendStickerRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            sticker: self
                .sticker
                .ok_or_else(|| WapiError::InvalidParameter("sticker is required".into()))?,
            delay: self.delay,
            link_preview: self.link_preview,
            mentions_every_one: self.mentions_every_one,
            mentioned: self.mentioned,
            quoted: self.quoted,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendStickerResponse {}

pub struct SendSticker {
    pub instance: String,
    pub body: SendStickerRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendSticker {
    type Request = SendStickerRequest;
    type Response = SendStickerResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendSticker/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_sticker(
    client: &Client,
    instance: impl Into<String>,
    request: &SendStickerRequest,
) -> Result<SendStickerResponse> {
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
        .execute_endpoint(&SendSticker {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_sticker(
        &self,
        instance: impl Into<String>,
        request: &SendStickerRequest,
    ) -> Result<SendStickerResponse> {
        send_sticker(self, instance, request).await
    }
}
