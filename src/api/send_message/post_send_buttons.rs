use super::post_send_plain_text::{MessageKey, QuotedMessage};
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ButtonItem {
    pub title: String,
    pub display_text: String,
    pub id: String,
}

impl ButtonItem {
    pub fn validate(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "button title cannot be empty".into(),
            ));
        }
        if !["reply", "url", "call"].contains(&self.title.as_str()) {
            return Err(WapiError::InvalidParameter(
                "button title must be one of: reply, url, call".into(),
            ));
        }
        if self.display_text.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "button displayText cannot be empty".into(),
            ));
        }
        if self.id.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "button id cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendButtonsRequest {
    pub number: String,
    pub title: String,
    pub description: String,
    pub footer: String,
    pub buttons: Vec<ButtonItem>,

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

impl SendButtonsRequest {
    pub fn builder() -> SendButtonsRequestBuilder {
        SendButtonsRequestBuilder::default()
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
        if self.footer.trim().is_empty() {
            return Err(WapiError::InvalidParameter("footer cannot be empty".into()));
        }
        if self.buttons.is_empty() {
            return Err(WapiError::InvalidParameter(
                "buttons must contain at least one button".into(),
            ));
        }
        for button in &self.buttons {
            button.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendButtonsRequestBuilder {
    number: Option<String>,
    title: Option<String>,
    description: Option<String>,
    footer: Option<String>,
    buttons: Vec<ButtonItem>,
    delay: Option<u64>,
    link_preview: Option<bool>,
    mentions_every_one: Option<bool>,
    mentioned: Option<Vec<String>>,
    quoted: Option<QuotedMessage>,
}

impl SendButtonsRequestBuilder {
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
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }
    pub fn add_button(mut self, button: ButtonItem) -> Self {
        self.buttons.push(button);
        self
    }
    pub fn buttons(mut self, buttons: Vec<ButtonItem>) -> Self {
        self.buttons = buttons;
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

    pub fn build(self) -> Result<SendButtonsRequest> {
        Ok(SendButtonsRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            title: self
                .title
                .ok_or_else(|| WapiError::InvalidParameter("title is required".into()))?,
            description: self
                .description
                .ok_or_else(|| WapiError::InvalidParameter("description is required".into()))?,
            footer: self
                .footer
                .ok_or_else(|| WapiError::InvalidParameter("footer is required".into()))?,
            buttons: self.buttons,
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
pub struct ButtonsMessageResponse {
    pub message_context_info: MessageContextInfo,
    pub poll_creation_message: PollCreationMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendButtonsResponse {
    pub key: MessageKey,
    pub message: serde_json::Value,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendButtons {
    pub instance: String,
    pub body: SendButtonsRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendButtons {
    type Request = SendButtonsRequest;
    type Response = SendButtonsResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendButtons/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_buttons(
    client: &Client,
    instance: impl Into<String>,
    request: &SendButtonsRequest,
) -> Result<SendButtonsResponse> {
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
        .execute_endpoint(&SendButtons {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_buttons(
        &self,
        instance: impl Into<String>,
        request: &SendButtonsRequest,
    ) -> Result<SendButtonsResponse> {
        send_buttons(self, instance, request).await
    }
}
