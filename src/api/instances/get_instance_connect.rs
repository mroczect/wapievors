use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct InstanceConnectRequest {
    pub instance: String,

    pub number: Option<String>,
}

impl InstanceConnectRequest {
    pub fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: instance.into(),
            number: None,
        }
    }

    pub fn builder(instance: impl Into<String>) -> InstanceConnectRequestBuilder {
        InstanceConnectRequestBuilder::new(instance)
    }

    pub fn validate(&self) -> Result<()> {
        if self.instance.is_empty() {
            return Err(WapiError::InvalidParameter(
                "instance name cannot be empty".into(),
            ));
        }

        if let Some(ref num) = self.number {
            if num.is_empty() {
                return Err(WapiError::InvalidParameter(
                    "number cannot be empty if provided".into(),
                ));
            }
            let trimmed = num.trim_start_matches('+');
            if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
                return Err(WapiError::InvalidParameter(
                    "number must contain only digits and optional leading '+'".into(),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct InstanceConnectRequestBuilder {
    instance: Option<String>,
    number: Option<String>,
}

impl InstanceConnectRequestBuilder {
    fn new(instance: impl Into<String>) -> Self {
        Self {
            instance: Some(instance.into()),
            ..Default::default()
        }
    }

    pub fn with_number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    pub fn build(self) -> InstanceConnectRequest {
        InstanceConnectRequest {
            instance: self.instance.expect("instance name is required"),
            number: self.number,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceConnectResponse {
    pub pairing_code: String,

    pub code: String,

    pub count: i32,
}

pub struct InstanceConnect {
    pub request: InstanceConnectRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for InstanceConnect {
    type Request = ();
    type Response = InstanceConnectResponse;

    fn method(&self) -> Method {
        Method::GET
    }

    fn path(&self) -> String {
        let base = format!("/instance/connect/{}", self.request.instance);
        if let Some(ref number) = self.request.number {
            format!("{}?number={}", base, number)
        } else {
            base
        }
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn instance_connect(
    client: &Client,
    request: &InstanceConnectRequest,
) -> Result<InstanceConnectResponse> {
    request.validate()?;
    client
        .execute_endpoint(&InstanceConnect {
            request: request.clone(),
        })
        .await
}

impl Client {
    pub async fn instance_connect(
        &self,
        request: &InstanceConnectRequest,
    ) -> Result<InstanceConnectResponse> {
        instance_connect(self, request).await
    }
}
