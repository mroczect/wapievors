use super::post_send_plain_text::{MessageKey, QuotedMessage};
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RowItem {
    pub title: String,
    pub description: String,
    pub row_id: String,
}

impl RowItem {
    pub fn validate(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "row title cannot be empty".into(),
            ));
        }
        if self.description.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "row description cannot be empty".into(),
            ));
        }
        if self.row_id.trim().is_empty() {
            return Err(WapiError::InvalidParameter("row id cannot be empty".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionValue {
    pub title: String,
    pub rows: Vec<RowItem>,
}

impl SectionValue {
    pub fn validate(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "section title cannot be empty".into(),
            ));
        }
        if self.rows.is_empty() {
            return Err(WapiError::InvalidParameter(
                "each section must have at least one row".into(),
            ));
        }
        for row in &self.rows {
            row.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendListRequest {
    pub number: String,
    pub title: String,
    pub description: String,
    pub button_text: String,
    pub footer_text: String,
    pub values: Vec<SectionValue>,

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

impl SendListRequest {
    pub fn builder() -> SendListRequestBuilder {
        SendListRequestBuilder::default()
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
        if self.title.trim().is_empty() {
            return Err(WapiError::InvalidParameter("title cannot be empty".into()));
        }
        if self.description.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "description cannot be empty".into(),
            ));
        }
        if self.button_text.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "buttonText cannot be empty".into(),
            ));
        }
        if self.footer_text.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "footerText cannot be empty".into(),
            ));
        }
        if self.values.is_empty() {
            return Err(WapiError::InvalidParameter(
                "values must contain at least one section".into(),
            ));
        }
        for section in &self.values {
            section.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendListRequestBuilder {
    number: Option<String>,
    title: Option<String>,
    description: Option<String>,
    button_text: Option<String>,
    footer_text: Option<String>,
    values: Vec<SectionValue>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendListRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }
    pub fn button_text(mut self, text: impl Into<String>) -> Self {
        self.button_text = Some(text.into());
        self
    }
    pub fn footer_text(mut self, text: impl Into<String>) -> Self {
        self.footer_text = Some(text.into());
        self
    }
    pub fn add_section(mut self, section: SectionValue) -> Self {
        self.values.push(section);
        self
    }
    pub fn sections(mut self, sections: Vec<SectionValue>) -> Self {
        self.values = sections;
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

    pub fn build(self) -> Result<SendListRequest> {
        Ok(SendListRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            title: self
                .title
                .ok_or_else(|| WapiError::InvalidParameter("title is required".into()))?,
            description: self
                .description
                .ok_or_else(|| WapiError::InvalidParameter("description is required".into()))?,
            button_text: self
                .button_text
                .ok_or_else(|| WapiError::InvalidParameter("buttonText is required".into()))?,
            footer_text: self
                .footer_text
                .ok_or_else(|| WapiError::InvalidParameter("footerText is required".into()))?,
            values: self.values,
            delay: self.delay,
            link_preview: self.link_preview,
            mentions_every_one: self.mentions_every_one,
            mentioned: self.mentioned,
            quoted: self.quoted,
        })
    }
}

use super::post_send_poll::{MessageContextInfo, PollCreationMessage};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMessageResponse {
    pub message_context_info: MessageContextInfo,
    pub poll_creation_message: PollCreationMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendListResponse {
    pub key: MessageKey,
    pub message: ListMessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendList {
    pub instance: String,
    pub body: SendListRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendList {
    type Request = SendListRequest;
    type Response = SendListResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendList/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_list(
    client: &Client,
    instance: impl Into<String>,
    request: &SendListRequest,
) -> Result<SendListResponse> {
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
        .execute_endpoint(&SendList {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_list(
        &self,
        instance: impl Into<String>,
        request: &SendListRequest,
    ) -> Result<SendListResponse> {
        send_list(self, instance, request).await
    }
}
