mod client;
pub mod config;
pub mod env;
pub mod error;
pub mod macros;
pub mod traits;
pub mod types;

pub use client::Client;

pub mod prelude {
    pub use super::Client;
    pub use super::error::{Result, WapiError};
    pub use super::types::{ApiResponse, ErrorResponse};
}
