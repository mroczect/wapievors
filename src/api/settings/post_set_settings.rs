use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetSettingsRequest {
    pub reject_call: bool,
    pub msg_call: String,
    pub groups_ignore: bool,
    pub always_online: bool,
    pub read_messages: bool,
    pub read_status: bool,
    pub sync_full_history: bool,
}

impl SetSettingsRequest {
    pub fn builder() -> SetSettingsRequestBuilder {
        SetSettingsRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SetSettingsRequestBuilder {
    reject_call: Option<bool>,
    msg_call: Option<String>,
    groups_ignore: Option<bool>,
    always_online: Option<bool>,
    read_messages: Option<bool>,
    read_status: Option<bool>,
    sync_full_history: Option<bool>,
}

impl SetSettingsRequestBuilder {
    pub fn reject_call(mut self, value: bool) -> Self {
        self.reject_call = Some(value);
        self
    }

    pub fn msg_call(mut self, value: impl Into<String>) -> Self {
        self.msg_call = Some(value.into());
        self
    }

    pub fn groups_ignore(mut self, value: bool) -> Self {
        self.groups_ignore = Some(value);
        self
    }

    pub fn always_online(mut self, value: bool) -> Self {
        self.always_online = Some(value);
        self
    }

    pub fn read_messages(mut self, value: bool) -> Self {
        self.read_messages = Some(value);
        self
    }

    pub fn read_status(mut self, value: bool) -> Self {
        self.read_status = Some(value);
        self
    }

    pub fn sync_full_history(mut self, value: bool) -> Self {
        self.sync_full_history = Some(value);
        self
    }

    pub fn build(self) -> SetSettingsRequest {
        SetSettingsRequest {
            reject_call: self.reject_call.expect("reject_call is required"),
            msg_call: self.msg_call.expect("msg_call is required"),
            groups_ignore: self.groups_ignore.expect("groups_ignore is required"),
            always_online: self.always_online.expect("always_online is required"),
            read_messages: self.read_messages.expect("read_messages is required"),
            read_status: self.read_status.expect("read_status is required"),
            sync_full_history: self
                .sync_full_history
                .expect("sync_full_history is required"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetSettingsResponse {
    pub settings: SettingsDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDetail {
    pub instance_name: String,
    pub settings: SettingsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SettingsConfig {
    pub reject_call: bool,
    pub groups_ignore: bool,
    pub always_online: bool,
    pub read_messages: bool,
    pub read_status: bool,
    pub sync_full_history: bool,
}

pub struct SetSettings {
    pub instance: String,
    pub body: SetSettingsRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SetSettings {
    type Request = SetSettingsRequest;
    type Response = SetSettingsResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/settings/set/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn set_settings(
    client: &Client,
    instance: impl Into<String>,
    request: &SetSettingsRequest,
) -> Result<SetSettingsResponse> {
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
        .execute_endpoint(&SetSettings {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn set_settings(
        &self,
        instance: impl Into<String>,
        request: &SetSettingsRequest,
    ) -> Result<SetSettingsResponse> {
        set_settings(self, instance, request).await
    }
}
