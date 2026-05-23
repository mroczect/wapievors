use super::post_send_plain_text::{MessageKey, QuotedMessage};
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendLocationRequest {
    pub number: String,
    pub name: String,
    pub address: String,
    pub latitude: f64,
    pub longitude: f64,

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

impl SendLocationRequest {
    pub fn builder() -> SendLocationRequestBuilder {
        SendLocationRequestBuilder::default()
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

        if self.address.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "address cannot be empty".into(),
            ));
        }

        if !(-90.0..=90.0).contains(&self.latitude) {
            return Err(WapiError::InvalidParameter(
                "latitude must be between -90 and 90".into(),
            ));
        }
        if !(-180.0..=180.0).contains(&self.longitude) {
            return Err(WapiError::InvalidParameter(
                "longitude must be between -180 and 180".into(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendLocationRequestBuilder {
    number: Option<String>,
    name: Option<String>,
    address: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendLocationRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }
    pub fn latitude(mut self, latitude: f64) -> Self {
        self.latitude = Some(latitude);
        self
    }
    pub fn longitude(mut self, longitude: f64) -> Self {
        self.longitude = Some(longitude);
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

    pub fn build(self) -> Result<SendLocationRequest> {
        Ok(SendLocationRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            name: self
                .name
                .ok_or_else(|| WapiError::InvalidParameter("name is required".into()))?,
            address: self
                .address
                .ok_or_else(|| WapiError::InvalidParameter("address is required".into()))?,
            latitude: self
                .latitude
                .ok_or_else(|| WapiError::InvalidParameter("latitude is required".into()))?,
            longitude: self
                .longitude
                .ok_or_else(|| WapiError::InvalidParameter("longitude is required".into()))?,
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
pub struct LocationMessage {
    pub degrees_latitude: f64,
    pub degrees_longitude: f64,
    pub name: String,
    pub address: String,
    pub context_info: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub location_message: LocationMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendLocationResponse {
    pub key: MessageKey,
    pub message: MessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendLocation {
    pub instance: String,
    pub body: SendLocationRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendLocation {
    type Request = SendLocationRequest;
    type Response = SendLocationResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendLocation/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_location(
    client: &Client,
    instance: impl Into<String>,
    request: &SendLocationRequest,
) -> Result<SendLocationResponse> {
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
        .execute_endpoint(&SendLocation {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_location(
        &self,
        instance: impl Into<String>,
        request: &SendLocationRequest,
    ) -> Result<SendLocationResponse> {
        send_location(self, instance, request).await
    }
}
