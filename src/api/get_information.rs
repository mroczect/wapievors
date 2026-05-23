use crate::handler::error::Result;
use crate::handler::{AsyncEndpoint, Client};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InformationResponse {
    pub status: i32,
    pub message: String,
    pub version: String,
    pub swagger: String,
    pub manager: String,
    pub documentation: String,
}

pub struct GetInformation;

#[async_trait::async_trait]
impl AsyncEndpoint for GetInformation {
    type Request = ();
    type Response = InformationResponse;

    fn method(&self) -> Method {
        Method::GET
    }

    fn path(&self) -> String {
        "/".to_string()
    }
}

pub async fn get_information(client: &Client) -> Result<InformationResponse> {
    client.execute_endpoint(&GetInformation).await
}

impl Client {
    pub async fn get_information(&self) -> Result<InformationResponse> {
        get_information(self).await
    }
}
