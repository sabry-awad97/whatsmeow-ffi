use thiserror::Error;

/// Errors that can occur when using the WhatsApp client
#[derive(Error, Debug)]
pub enum WhatsAppError {
    #[error("FFI library error: {0}")]
    FfiError(String),

    #[error("Invalid client handle")]
    InvalidHandle,

    #[error("Client not connected")]
    NotConnected,

    #[error("Invalid JID format: {0}")]
    InvalidJid(String),

    #[error("Failed to send message: {0}")]
    SendFailed(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Library loading error: {0}")]
    LibraryError(#[from] libloading::Error),

    #[error("Channel error: {0}")]
    ChannelError(String),
}

impl From<i32> for WhatsAppError {
    fn from(error_code: i32) -> Self {
        match error_code {
            0 => WhatsAppError::Internal("No error".to_string()),
            1 => WhatsAppError::InvalidHandle,
            2 => WhatsAppError::NotConnected,
            3 => WhatsAppError::InvalidJid("Invalid JID format".to_string()),
            4 => WhatsAppError::SendFailed("Send operation failed".to_string()),
            5 => WhatsAppError::Internal("Internal error occurred".to_string()),
            _ => WhatsAppError::Internal(format!("Unknown error code: {}", error_code)),
        }
    }
}

pub type Result<T> = std::result::Result<T, WhatsAppError>;
