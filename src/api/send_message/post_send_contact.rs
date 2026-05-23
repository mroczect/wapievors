use super::post_send_plain_text::MessageKey;
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactItem {
    pub full_name: String,
    pub wuid: String,
    pub phone_number: String,
    pub organization: String,
    pub email: String,
    pub url: String,
}

impl ContactItem {
    pub fn validate(&self) -> Result<()> {
        if self.full_name.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact full_name cannot be empty".into(),
            ));
        }
        if self.wuid.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact wuid cannot be empty".into(),
            ));
        }

        let trimmed_wuid = self.wuid.trim_start_matches('+');
        if trimmed_wuid.is_empty() || !trimmed_wuid.chars().all(|c| c.is_ascii_digit()) {
            return Err(WapiError::InvalidParameter(
                "wuid must contain only digits and an optional leading '+'".into(),
            ));
        }
        if self.phone_number.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact phone_number cannot be empty".into(),
            ));
        }
        if self.organization.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact organization cannot be empty".into(),
            ));
        }
        if self.email.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact email cannot be empty".into(),
            ));
        }

        if !self.email.contains('@') {
            return Err(WapiError::InvalidParameter(
                "contact email format is invalid".into(),
            ));
        }
        if self.url.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact url cannot be empty".into(),
            ));
        }

        if !self.url.starts_with("http://") && !self.url.starts_with("https://") {
            if !self.url.contains('.') {
                return Err(WapiError::InvalidParameter(
                    "contact url format is invalid".into(),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendContactRequest {
    pub number: String,
    pub contact: Vec<ContactItem>,
}

impl SendContactRequest {
    pub fn builder() -> SendContactRequestBuilder {
        SendContactRequestBuilder::default()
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

        if self.contact.is_empty() {
            return Err(WapiError::InvalidParameter(
                "contact must contain at least one item".into(),
            ));
        }
        for item in &self.contact {
            item.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendContactRequestBuilder {
    number: Option<String>,
    contact: Vec<ContactItem>,
}

impl SendContactRequestBuilder {
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    pub fn contact(mut self, contacts: Vec<ContactItem>) -> Self {
        self.contact = contacts;
        self
    }

    pub fn add_contact(mut self, contact: ContactItem) -> Self {
        self.contact.push(contact);
        self
    }

    pub fn build(self) -> Result<SendContactRequest> {
        Ok(SendContactRequest {
            number: self
                .number
                .ok_or_else(|| WapiError::InvalidParameter("number is required".into()))?,
            contact: self.contact,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactMessageResponse {
    pub display_name: String,
    pub vcard: String,
    pub context_info: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub contact_message: ContactMessageResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendContactResponse {
    pub key: MessageKey,
    pub message: MessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendContact {
    pub instance: String,
    pub body: SendContactRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendContact {
    type Request = SendContactRequest;
    type Response = SendContactResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendContact/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_contact(
    client: &Client,
    instance: impl Into<String>,
    request: &SendContactRequest,
) -> Result<SendContactResponse> {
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
        .execute_endpoint(&SendContact {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_contact(
        &self,
        instance: impl Into<String>,
        request: &SendContactRequest,
    ) -> Result<SendContactResponse> {
        send_contact(self, instance, request).await
    }
}
