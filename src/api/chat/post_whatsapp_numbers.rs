use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsAppNumbersRequest {
    pub numbers: Vec<String>,
}

impl WhatsAppNumbersRequest {
    pub fn builder() -> WhatsAppNumbersRequestBuilder {
        WhatsAppNumbersRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.numbers.is_empty() {
            return Err(WapiError::InvalidParameter(
                "numbers cannot be empty".into(),
            ));
        }
        for num in &self.numbers {
            let trimmed = num.trim_start_matches('+');
            if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
                return Err(WapiError::InvalidParameter(
                    format!("invalid number: {}", num).into(),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct WhatsAppNumbersRequestBuilder {
    numbers: Vec<String>,
}

impl WhatsAppNumbersRequestBuilder {
    pub fn add_number(mut self, number: impl Into<String>) -> Self {
        self.numbers.push(number.into());
        self
    }
    pub fn numbers(mut self, numbers: Vec<String>) -> Self {
        self.numbers = numbers;
        self
    }
    pub fn build(self) -> Result<WhatsAppNumbersRequest> {
        Ok(WhatsAppNumbersRequest {
            numbers: self.numbers,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumberCheckResult {
    pub exists: bool,
    pub jid: String,
    pub number: String,
}

pub type WhatsAppNumbersResponse = Vec<NumberCheckResult>;

pub struct WhatsAppNumbers {
    pub instance: String,
    pub body: WhatsAppNumbersRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for WhatsAppNumbers {
    type Request = WhatsAppNumbersRequest;
    type Response = WhatsAppNumbersResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/chat/whatsappNumbers/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn whatsapp_numbers(
    client: &Client,
    instance: impl Into<String>,
    request: &WhatsAppNumbersRequest,
) -> Result<WhatsAppNumbersResponse> {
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
        .execute_endpoint(&WhatsAppNumbers {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn whatsapp_numbers(
        &self,
        instance: impl Into<String>,
        request: &WhatsAppNumbersRequest,
    ) -> Result<WhatsAppNumbersResponse> {
        whatsapp_numbers(self, instance, request).await
    }
}
