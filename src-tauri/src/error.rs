use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("cache error: {0}")]
    Cache(String),
    #[error("rate limited on '{bucket}' (retry after {retry_after_ms}ms)")]
    RateLimited {
        bucket: String,
        retry_after_ms: u64,
        remaining: u32,
    },
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: String,
    pub message: String,
}

impl From<AppError> for IpcError {
    fn from(err: AppError) -> Self {
        let code = match &err {
            AppError::Config(_) => "CONFIG_ERROR",
            AppError::Parse(_) => "PARSE_ERROR",
            AppError::Network(_) => "NETWORK_ERROR",
            AppError::Cache(_) => "CACHE_ERROR",
            AppError::RateLimited { .. } => "RATE_LIMITED",
            AppError::Internal(_) => "INTERNAL_ERROR",
        };
        Self {
            code: code.to_string(),
            message: err.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_app_error_to_ipc_error_json() {
        let ipc_err: IpcError = AppError::Config("invalid hotkey".to_string()).into();
        let json = serde_json::to_value(&ipc_err).expect("serialize IpcError");
        assert_eq!(json["code"], "CONFIG_ERROR");
        assert_eq!(json["message"], "configuration error: invalid hotkey");
    }
}
