use crate::handler::error::Result;
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchInstancesRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<String>,
}

impl FetchInstancesRequest {
    pub fn builder() -> FetchInstancesRequestBuilder {
        FetchInstancesRequestBuilder::default()
    }

    pub fn validate(&self) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FetchInstancesRequestBuilder {
    instance_name: Option<String>,
    instance_id: Option<String>,
}

impl FetchInstancesRequestBuilder {
    pub fn with_instance_name(mut self, name: impl Into<String>) -> Self {
        self.instance_name = Some(name.into());
        self
    }

    pub fn with_instance_id(mut self, id: impl Into<String>) -> Self {
        self.instance_id = Some(id.into());
        self
    }

    pub fn build(self) -> FetchInstancesRequest {
        FetchInstancesRequest {
            instance_name: self.instance_name,
            instance_id: self.instance_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceIntegration {
    pub integration: Option<String>,

    pub webhook_wa_business: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceDetail {
    pub instance_name: String,

    pub instance_id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_picture_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_status: Option<String>,

    pub status: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_url: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub apikey: Option<String>,

    pub integration: InstanceIntegration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceWrapper {
    pub instance: InstanceDetail,
}

pub type FetchInstancesResponse = Vec<InstanceWrapper>;

pub struct FetchInstances {
    pub query: Option<FetchInstancesRequest>,
}

#[async_trait::async_trait]
impl AsyncEndpoint for FetchInstances {
    type Request = ();
    type Response = FetchInstancesResponse;

    fn method(&self) -> Method {
        Method::GET
    }

    fn path(&self) -> String {
        let base = "/instance/fetchInstances".to_string();
        if let Some(ref query) = self.query {
            let params = serde_urlencoded::to_string(query).unwrap_or_default();
            if !params.is_empty() {
                return format!("{}?{}", base, params);
            }
        }
        base
    }

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}

pub async fn fetch_instances(
    client: &Client,
    request: Option<&FetchInstancesRequest>,
) -> Result<FetchInstancesResponse> {
    if let Some(req) = request {
        req.validate()?;
    }
    client
        .execute_endpoint(&FetchInstances {
            query: request.cloned(),
        })
        .await
}

impl Client {
    pub async fn fetch_instances(
        &self,
        request: Option<&FetchInstancesRequest>,
    ) -> Result<FetchInstancesResponse> {
        fetch_instances(self, request).await
    }
}

mod serde_urlencoded {
    use serde::Serialize;

    pub fn to_string<T: Serialize>(value: &T) -> Result<String, String> {
        serde_urlencoded::to_string(value).map_err(|e| e.to_string())
    }
}
