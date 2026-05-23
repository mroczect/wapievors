use super::post_send_plain_text::{MessageKey, QuotedMessage};
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendWhatsAppAudioRequest {
    pub number: String,
    pub audio: String,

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

impl SendWhatsAppAudioRequest {
    pub fn builder() -> SendWhatsAppAudioRequestBuilder {
        SendWhatsAppAudioRequestBuilder::default()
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
        if self.audio.trim().is_empty() {
            return Err(WapiError::InvalidParameter("audio cannot be empty".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendWhatsAppAudioRequestBuilder {
    number: Option<String>,
    audio: Option<String>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendWhatsAppAudioRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }
    pub fn audio(mut self, audio: impl Into<String>) -> Self {
        self.audio = Some(audio.into());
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

    pub fn build(self) -> Result<SendWhatsAppAudioRequest> {
        Ok(SendWhatsAppAudioRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            audio: self
                .audio
                .ok_or_else(|| WapiError::InvalidParameter("audio is required".into()))?,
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
pub struct AudioMessage {
    pub url: String,
    pub mimetype: String,
    pub file_sha256: String,
    pub file_length: String,
    pub seconds: i32,
    pub ptt: bool,
    pub media_key: String,
    pub file_enc_sha256: String,
    pub direct_path: String,
    pub media_key_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub audio_message: AudioMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendWhatsAppAudioResponse {
    pub key: MessageKey,
    pub message: MessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendWhatsAppAudio {
    pub instance: String,
    pub body: SendWhatsAppAudioRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendWhatsAppAudio {
    type Request = SendWhatsAppAudioRequest;
    type Response = SendWhatsAppAudioResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendWhatsAppAudio/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_whatsapp_audio(
    client: &Client,
    instance: impl Into<String>,
    request: &SendWhatsAppAudioRequest,
) -> Result<SendWhatsAppAudioResponse> {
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
        .execute_endpoint(&SendWhatsAppAudio {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_whatsapp_audio(
        &self,
        instance: impl Into<String>,
        request: &SendWhatsAppAudioRequest,
    ) -> Result<SendWhatsAppAudioResponse> {
        send_whatsapp_audio(self, instance, request).await
    }
}
