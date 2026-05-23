use crate::handler::Client;
use crate::handler::error::Result;
use crate::handler::traits::AsyncEndpoint;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Integration {
    #[serde(rename = "WHATSAPP-BAILEYS")]
    WhatsAppBaileys,

    #[serde(rename = "WHATSAPP-BUSINESS")]
    WhatsAppBusiness,
}

impl Default for Integration {
    fn default() -> Self {
        Self::WhatsAppBaileys
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct InstanceWebhookConfig {
    pub url: Option<String>,

    pub by_events: bool,

    pub base64: bool,

    pub headers: Option<WebhookHeaders>,

    pub events: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WebhookHeaders {
    pub authorization: Option<String>,

    #[serde(rename = "Content-Type")]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RabbitMqConfig {
    pub enabled: bool,

    pub events: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SqsConfig {
    pub enabled: bool,

    pub events: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatwootConfig {
    pub account_id: Option<i32>,

    pub token: Option<String>,

    pub url: Option<String>,

    pub sign_msg: bool,

    pub reopen_conversation: bool,

    pub conversation_pending: bool,

    pub import_contacts: bool,

    pub name_inbox: Option<String>,

    pub merge_brazil_contacts: bool,

    pub import_messages: bool,

    pub days_limit_import_messages: Option<i32>,

    pub organization: Option<String>,

    pub logo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInstanceRequest {
    pub instance_name: String,

    pub integration: Integration,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub qrcode: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub reject_call: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_call: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups_ignore: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub always_online: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_messages: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_status: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_full_history: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_port: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_protocol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_password: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<InstanceWebhookConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rabbitmq: Option<RabbitMqConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sqs: Option<SqsConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chatwoot: Option<ChatwootConfig>,
}

impl CreateInstanceRequest {
    pub fn builder(
        instance_name: impl Into<String>,
        integration: Integration,
    ) -> CreateInstanceRequestBuilder {
        CreateInstanceRequestBuilder::new(instance_name, integration)
    }

    pub fn validate(&self) -> Result<()> {
        if self.instance_name.is_empty() {
            return Err(crate::handler::error::WapiError::InvalidParameter(
                "instance_name cannot be empty".into(),
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct CreateInstanceRequestBuilder {
    instance_name: Option<String>,
    integration: Option<Integration>,
    token: Option<String>,
    qrcode: Option<bool>,
    number: Option<String>,
    reject_call: Option<bool>,
    msg_call: Option<String>,
    groups_ignore: Option<bool>,
    always_online: Option<bool>,
    read_messages: Option<bool>,
    read_status: Option<bool>,
    sync_full_history: Option<bool>,
    proxy_host: Option<String>,
    proxy_port: Option<String>,
    proxy_protocol: Option<String>,
    proxy_username: Option<String>,
    proxy_password: Option<String>,
    webhook: Option<InstanceWebhookConfig>,
    rabbitmq: Option<RabbitMqConfig>,
    sqs: Option<SqsConfig>,
    chatwoot: Option<ChatwootConfig>,
}

impl CreateInstanceRequestBuilder {
    fn new(instance_name: impl Into<String>, integration: Integration) -> Self {
        Self {
            instance_name: Some(instance_name.into()),
            integration: Some(integration),
            ..Default::default()
        }
    }

    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    pub fn with_qrcode(mut self, enabled: bool) -> Self {
        self.qrcode = Some(enabled);
        self
    }

    pub fn with_number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    pub fn with_reject_call(mut self, reject: bool) -> Self {
        self.reject_call = Some(reject);
        self
    }

    pub fn with_msg_call(mut self, msg: impl Into<String>) -> Self {
        self.msg_call = Some(msg.into());
        self
    }

    pub fn with_groups_ignore(mut self, ignore: bool) -> Self {
        self.groups_ignore = Some(ignore);
        self
    }

    pub fn with_always_online(mut self, always: bool) -> Self {
        self.always_online = Some(always);
        self
    }

    pub fn with_read_messages(mut self, read: bool) -> Self {
        self.read_messages = Some(read);
        self
    }

    pub fn with_read_status(mut self, status: bool) -> Self {
        self.read_status = Some(status);
        self
    }

    pub fn with_sync_full_history(mut self, sync: bool) -> Self {
        self.sync_full_history = Some(sync);
        self
    }

    pub fn with_proxy_host(mut self, host: impl Into<String>) -> Self {
        self.proxy_host = Some(host.into());
        self
    }

    pub fn with_proxy_port(mut self, port: impl Into<String>) -> Self {
        self.proxy_port = Some(port.into());
        self
    }

    pub fn with_proxy_protocol(mut self, protocol: impl Into<String>) -> Self {
        self.proxy_protocol = Some(protocol.into());
        self
    }

    pub fn with_proxy_username(mut self, username: impl Into<String>) -> Self {
        self.proxy_username = Some(username.into());
        self
    }

    pub fn with_proxy_password(mut self, password: impl Into<String>) -> Self {
        self.proxy_password = Some(password.into());
        self
    }

    pub fn with_webhook(mut self, config: InstanceWebhookConfig) -> Self {
        self.webhook = Some(config);
        self
    }

    pub fn with_rabbitmq(mut self, config: RabbitMqConfig) -> Self {
        self.rabbitmq = Some(config);
        self
    }

    pub fn with_sqs(mut self, config: SqsConfig) -> Self {
        self.sqs = Some(config);
        self
    }

    pub fn with_chatwoot(mut self, config: ChatwootConfig) -> Self {
        self.chatwoot = Some(config);
        self
    }

    pub fn build(self) -> CreateInstanceRequest {
        CreateInstanceRequest {
            instance_name: self.instance_name.expect("instance_name is required"),
            integration: self.integration.expect("integration is required"),
            token: self.token,
            qrcode: self.qrcode,
            number: self.number,
            reject_call: self.reject_call,
            msg_call: self.msg_call,
            groups_ignore: self.groups_ignore,
            always_online: self.always_online,
            read_messages: self.read_messages,
            read_status: self.read_status,
            sync_full_history: self.sync_full_history,
            proxy_host: self.proxy_host,
            proxy_port: self.proxy_port,
            proxy_protocol: self.proxy_protocol,
            proxy_username: self.proxy_username,
            proxy_password: self.proxy_password,
            webhook: self.webhook,
            rabbitmq: self.rabbitmq,
            sqs: self.sqs,
            chatwoot: self.chatwoot,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceInfo {
    pub instance_name: String,

    pub instance_id: String,

    pub webhook_wa_business: Option<String>,

    pub access_token_wa_business: String,

    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HashInfo {
    pub apikey: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceSettings {
    pub reject_call: bool,
    pub msg_call: String,
    pub groups_ignore: bool,
    pub always_online: bool,
    pub read_messages: bool,
    pub read_status: bool,
    pub sync_full_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInstanceResponse {
    pub instance: InstanceInfo,

    pub hash: HashInfo,

    pub settings: InstanceSettings,
}

pub struct CreateInstance {
    pub body: CreateInstanceRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for CreateInstance {
    type Request = CreateInstanceRequest;
    type Response = CreateInstanceResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        "/instance/create".to_string()
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn create_instance(
    client: &Client,
    request: &CreateInstanceRequest,
) -> Result<CreateInstanceResponse> {
    request.validate()?;
    client
        .execute_endpoint(&CreateInstance {
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn create_instance(
        &self,
        request: &CreateInstanceRequest,
    ) -> Result<CreateInstanceResponse> {
        create_instance(self, request).await
    }
}
