use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StatusType {
    Text,
    Image,
    Audio,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum StatusFont {
    #[serde(rename = "SERIF")]
    Serif,
    #[serde(rename = "NORICAN_REGULAR")]
    NoricanRegular,
    #[serde(rename = "BRYNDAN_WRITE")]
    BryndanWrite,
    #[serde(rename = "BEBASNEUE_REGULAR")]
    BebasNeueRegular,
    #[serde(rename = "OSWALD_HEAVY")]
    OswaldHeavy,
}

impl From<u8> for StatusFont {
    fn from(value: u8) -> Self {
        match value {
            1 => StatusFont::Serif,
            2 => StatusFont::NoricanRegular,
            3 => StatusFont::BryndanWrite,
            4 => StatusFont::BebasNeueRegular,
            5 => StatusFont::OswaldHeavy,
            _ => StatusFont::Serif,
        }
    }
}

impl From<StatusFont> for u8 {
    fn from(value: StatusFont) -> Self {
        match value {
            StatusFont::Serif => 1,
            StatusFont::NoricanRegular => 2,
            StatusFont::BryndanWrite => 3,
            StatusFont::BebasNeueRegular => 4,
            StatusFont::OswaldHeavy => 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendStatusRequest {
    #[serde(rename = "type")]
    pub status_type: StatusType,

    pub content: String,

    pub caption: String,

    pub background_color: String,

    pub font: u8,

    pub all_contacts: bool,

    pub status_jid_list: Vec<String>,
}

impl SendStatusRequest {
    pub fn builder() -> SendStatusRequestBuilder {
        SendStatusRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.content.is_empty() {
            return Err(WapiError::InvalidParameter(
                "content cannot be empty".into(),
            ));
        }
        if self.caption.is_empty() {
            return Err(WapiError::InvalidParameter(
                "caption cannot be empty".into(),
            ));
        }
        if !self.background_color.starts_with('#') || self.background_color.len() != 7 {
            return Err(WapiError::InvalidParameter(
                "background_color must be a hex color like #008000".into(),
            ));
        }
        if !(1..=5).contains(&self.font) {
            return Err(WapiError::InvalidParameter(
                "font must be between 1 and 5".into(),
            ));
        }
        if !self.all_contacts && self.status_jid_list.is_empty() {
            return Err(WapiError::InvalidParameter(
                "status_jid_list cannot be empty when all_contacts is false".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendStatusRequestBuilder {
    status_type: Option<StatusType>,
    content: Option<String>,
    caption: Option<String>,
    background_color: Option<String>,
    font: Option<u8>,
    all_contacts: Option<bool>,
    status_jid_list: Vec<String>,
}

impl SendStatusRequestBuilder {
    pub fn status_type(mut self, status_type: StatusType) -> Self {
        self.status_type = Some(status_type);
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn background_color(mut self, color: impl Into<String>) -> Self {
        self.background_color = Some(color.into());
        self
    }

    pub fn font(mut self, font: u8) -> Self {
        self.font = Some(font);
        self
    }

    pub fn font_enum(mut self, font: StatusFont) -> Self {
        self.font = Some(font.into());
        self
    }

    pub fn all_contacts(mut self, all_contacts: bool) -> Self {
        self.all_contacts = Some(all_contacts);
        self
    }

    pub fn status_jid_list(mut self, jids: Vec<String>) -> Self {
        self.status_jid_list = jids;
        self
    }

    pub fn add_status_jid(mut self, jid: impl Into<String>) -> Self {
        self.status_jid_list.push(jid.into());
        self
    }

    pub fn build(self) -> Result<SendStatusRequest> {
        Ok(SendStatusRequest {
            status_type: self
                .status_type
                .ok_or_else(|| WapiError::InvalidParameter("status_type is required".into()))?,
            content: self
                .content
                .ok_or_else(|| WapiError::InvalidParameter("content is required".into()))?,
            caption: self
                .caption
                .ok_or_else(|| WapiError::InvalidParameter("caption is required".into()))?,
            background_color: self.background_color.ok_or_else(|| {
                WapiError::InvalidParameter("background_color is required".into())
            })?,
            font: self
                .font
                .ok_or_else(|| WapiError::InvalidParameter("font is required".into()))?,
            all_contacts: self
                .all_contacts
                .ok_or_else(|| WapiError::InvalidParameter("all_contacts is required".into()))?,
            status_jid_list: self.status_jid_list,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendStatusResponse {
    pub key: StatusKey,
    pub message: StatusMessage,
    pub message_timestamp: String,
    pub status: String,
    pub participant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusKey {
    pub remote_jid: String,
    pub from_me: bool,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusMessage {
    pub extended_text_message: ExtendedTextStatusMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtendedTextStatusMessage {
    pub text: String,
    pub background_argb: Option<i64>,
    pub font: Option<String>,
}

pub struct SendStatus {
    pub instance: String,
    pub body: SendStatusRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendStatus {
    type Request = SendStatusRequest;
    type Response = SendStatusResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendStatus/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_status(
    client: &Client,
    instance: impl Into<String>,
    request: &SendStatusRequest,
) -> Result<SendStatusResponse> {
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
        .execute_endpoint(&SendStatus {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_status(
        &self,
        instance: impl Into<String>,
        request: &SendStatusRequest,
    ) -> Result<SendStatusResponse> {
        send_status(self, instance, request).await
    }
}
