use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

use super::post_send_plain_text::{MessageKey, QuotedMessage};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMediaRequest {
    pub number: String,

    pub mediatype: String,

    pub mimetype: String,

    pub caption: String,

    pub media: String,

    pub file_name: String,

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

impl SendMediaRequest {
    pub fn builder() -> SendMediaRequestBuilder {
        SendMediaRequestBuilder::default()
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

        if self.mediatype.is_empty() {
            return Err(WapiError::InvalidParameter(
                "mediatype cannot be empty".into(),
            ));
        }

        if !["image", "video", "document", "audio"].contains(&self.mediatype.as_str()) {
            return Err(WapiError::InvalidParameter(
                "mediatype must be one of: image, video, document, audio".into(),
            ));
        }

        if self.mimetype.is_empty() {
            return Err(WapiError::InvalidParameter(
                "mimetype cannot be empty".into(),
            ));
        }

        if self.caption.is_empty() {
            return Err(WapiError::InvalidParameter(
                "caption cannot be empty".into(),
            ));
        }

        if self.media.is_empty() {
            return Err(WapiError::InvalidParameter("media cannot be empty".into()));
        }

        if self.file_name.is_empty() {
            return Err(WapiError::InvalidParameter(
                "file_name cannot be empty".into(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendMediaRequestBuilder {
    number: Option<String>,
    mediatype: Option<String>,
    mimetype: Option<String>,
    caption: Option<String>,
    media: Option<String>,
    file_name: Option<String>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendMediaRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    pub fn mediatype(mut self, mediatype: impl Into<String>) -> Self {
        self.mediatype = Some(mediatype.into());
        self
    }

    pub fn mimetype(mut self, mimetype: impl Into<String>) -> Self {
        self.mimetype = Some(mimetype.into());
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn media(mut self, media: impl Into<String>) -> Self {
        self.media = Some(media.into());
        self
    }

    pub fn file_name(mut self, file_name: impl Into<String>) -> Self {
        self.file_name = Some(file_name.into());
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

    pub fn build(self) -> Result<SendMediaRequest> {
        Ok(SendMediaRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            mediatype: self
                .mediatype
                .ok_or_else(|| WapiError::InvalidParameter("mediatype is required".into()))?,
            mimetype: self
                .mimetype
                .ok_or_else(|| WapiError::InvalidParameter("mimetype is required".into()))?,
            caption: self
                .caption
                .ok_or_else(|| WapiError::InvalidParameter("caption is required".into()))?,
            media: self
                .media
                .ok_or_else(|| WapiError::InvalidParameter("media is required".into()))?,
            file_name: self
                .file_name
                .ok_or_else(|| WapiError::InvalidParameter("file_name is required".into()))?,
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
pub struct SendMediaResponse {
    pub key: MessageKey,
    pub message: serde_json::Value,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendMedia {
    pub instance: String,
    pub body: SendMediaRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendMedia {
    type Request = SendMediaRequest;
    type Response = SendMediaResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendMedia/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_media(
    client: &Client,
    instance: impl Into<String>,
    request: &SendMediaRequest,
) -> Result<SendMediaResponse> {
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
        .execute_endpoint(&SendMedia {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_media(
        &self,
        instance: impl Into<String>,
        request: &SendMediaRequest,
    ) -> Result<SendMediaResponse> {
        send_media(self, instance, request).await
    }
}
