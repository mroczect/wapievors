#![allow(unused_imports)]
pub mod api;
pub mod handler;

pub mod r#async {
    pub use crate::handler::client;
}
pub mod blocking {
    pub use crate::handler::blocking::Client;
}
pub mod prelude {
    pub use crate::r#async::client as Asyncclient;
    pub use crate::r#async::client as Blockingclient;
    pub use crate::handler::config::Config;
    pub use crate::handler::error::{Result, WapiError};
    pub use crate::handler::types::{ApiResponse, ErrorResponse};
}
