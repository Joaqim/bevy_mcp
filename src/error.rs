use rmcp::{ErrorData as McpError, model::ErrorCode};
use serde_json::Value;

#[derive(Debug, thiserror::Error)]
pub enum BevyMcpError {
    #[error("BRP error {code}: {message}")]
    BrpError {
        code: i64,
        message: String,
        data: Option<Value>,
    },

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("target not found: {0}")]
    TargetNotFound(String),

    #[error("no default target configured")]
    NoDefaultTarget,

    #[error("JSON error: {0}")]
    Serde(#[from] serde_json::Error),
}

impl From<BevyMcpError> for McpError {
    fn from(err: BevyMcpError) -> Self {
        match err {
            BevyMcpError::BrpError {
                code,
                message,
                data,
            } => McpError::new(ErrorCode(code as i32), message, data),
            BevyMcpError::Http(e) => {
                McpError::internal_error(format!("HTTP error: {e}"), None)
            }
            BevyMcpError::TargetNotFound(name) => {
                McpError::invalid_params(format!("target not found: {name}"), None)
            }
            BevyMcpError::NoDefaultTarget => {
                McpError::invalid_params("no default target configured", None)
            }
            BevyMcpError::Serde(e) => {
                McpError::internal_error(format!("JSON error: {e}"), None)
            }
        }
    }
}
