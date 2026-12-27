use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptojackerError {
    #[error("Initialization failed: {0}")]
    InitializationError(String),

    #[error("System detection error: {0}")]
    SystemDetectionError(String),

    #[error("Mining error: {0}")]
    MiningError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("System info error: {0}")]
    SysInfoError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Process error: {0}")]
    ProcessError(String),
}