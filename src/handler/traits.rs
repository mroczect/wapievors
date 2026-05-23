use async_trait::async_trait;
use reqwest::Method;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

#[async_trait]
pub trait AsyncEndpoint: Send + Sync {
    type Request: Serialize + Debug + Send + Sync;

    type Response: DeserializeOwned + Send;

    fn method(&self) -> Method;

    fn path(&self) -> String;

    fn body(&self) -> Option<&Self::Request> {
        None
    }
}
pub trait BlockingEndpoint: Send + Sync {
    type Request: Serialize + Debug + Send + Sync;
    type Response: DeserializeOwned + Send;

    fn method(&self) -> Method;
    fn path(&self) -> String;
    fn body(&self) -> Option<&Self::Request> {
        None
    }
}
