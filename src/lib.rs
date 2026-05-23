#![allow(unused_imports)]
pub mod api;
pub mod handler;

pub mod prelude {
    pub use crate::handler::Client;
    pub use crate::handler::config::Config;
    pub use crate::handler::error::{Result, WapiError};
    pub use crate::handler::types::{ApiResponse, ErrorResponse};
}
