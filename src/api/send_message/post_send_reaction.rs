use super::post_send_plain_text::MessageKey;
use crate::handler::error::{Result, WapiError};
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendReactionRequest {
    pub key: MessageKey,
    pub reaction: String,
}

impl SendReactionRequest {
    pub fn builder() -> SendReactionRequestBuilder {
        SendReactionRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.key.remote_jid.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "key.remoteJid cannot be empty".into(),
            ));
        }
        if self.key.id.trim().is_empty() {
            return Err(WapiError::InvalidParameter("key.id cannot be empty".into()));
        }
        if self.reaction.trim().is_empty() {
            return Err(WapiError::InvalidParameter(
                "reaction cannot be empty".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct SendReactionRequestBuilder {
    remote_jid: Option<String>,
    from_me: Option<bool>,
    id: Option<String>,
    reaction: Option<String>,
}

impl SendReactionRequestBuilder {
    pub fn remote_jid(mut self, remote_jid: impl Into<String>) -> Self {
        self.remote_jid = Some(remote_jid.into());
        self
    }
    pub fn from_me(mut self, from_me: bool) -> Self {
        self.from_me = Some(from_me);
        self
    }
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn reaction(mut self, reaction: impl Into<String>) -> Self {
        self.reaction = Some(reaction.into());
        self
    }

    pub fn build(self) -> Result<SendReactionRequest> {
        let key = MessageKey {
            remote_jid: self
                .remote_jid
                .ok_or_else(|| WapiError::InvalidParameter("remoteJid is required".into()))?,
            from_me: self.from_me.unwrap_or(true),
            id: self
                .id
                .ok_or_else(|| WapiError::InvalidParameter("id is required".into()))?,
        };
        Ok(SendReactionRequest {
            key,
            reaction: self
                .reaction
                .ok_or_else(|| WapiError::InvalidParameter("reaction is required".into()))?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionMessage {
    pub key: MessageKey,
    pub text: String,
    pub sender_timestamp_ms: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub reaction_message: ReactionMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendReactionResponse {
    pub key: MessageKey,
    pub message: MessageResponse,
    pub message_timestamp: String,
    pub status: String,
}

pub struct SendReaction {
    pub instance: String,
    pub body: SendReactionRequest,
}

#[async_trait::async_trait]
impl AsyncEndpoint for SendReaction {
    type Request = SendReactionRequest;
    type Response = SendReactionResponse;

    fn method(&self) -> Method {
        Method::POST
    }

    fn path(&self) -> String {
        format!("/message/sendReaction/{}", self.instance)
    }

    fn body(&self) -> Option<&Self::Request> {
        Some(&self.body)
    }
}

pub async fn send_reaction(
    client: &Client,
    instance: impl Into<String>,
    request: &SendReactionRequest,
) -> Result<SendReactionResponse> {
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
        .execute_endpoint(&SendReaction {
            instance,
            body: request.clone(),
        })
        .await
}

impl Client {
    pub async fn send_reaction(
        &self,
        instance: impl Into<String>,
        request: &SendReactionRequest,
    ) -> Result<SendReactionResponse> {
        send_reaction(self, instance, request).await
    }
}
