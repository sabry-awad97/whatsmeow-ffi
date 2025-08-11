use serde::{Deserialize, Serialize};

/// Represents logging levels for the WhatsApp FFI library
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum LogLevel {
    Off = 0,
    Error = 1,
    Warn = 2,
    Info = 3,
    Debug = 4,
}

impl LogLevel {
    /// Convert from i32 to LogLevel
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(LogLevel::Off),
            1 => Some(LogLevel::Error),
            2 => Some(LogLevel::Warn),
            3 => Some(LogLevel::Info),
            4 => Some(LogLevel::Debug),
            _ => None,
        }
    }
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Info
    }
}

/// Represents a WhatsApp message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub from: String,
    pub text: String,
    pub timestamp: i64,
    pub message_id: String,
}

/// Connection status of the WhatsApp client
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    LoggedOut,
}

impl From<i32> for ConnectionStatus {
    fn from(value: i32) -> Self {
        match value {
            0 => ConnectionStatus::Disconnected,
            1 => ConnectionStatus::Connecting,
            2 => ConnectionStatus::Connected,
            3 => ConnectionStatus::LoggedOut,
            _ => ConnectionStatus::Disconnected,
        }
    }
}

/// Events that can be received from the WhatsApp client
#[derive(Debug, Clone)]
pub enum WhatsAppEvent {
    QRCode(String),
    MessageReceived(Message),
    ConnectionStatusChanged {
        status: ConnectionStatus,
        reason: Option<String>,
    },
    Error {
        code: i32,
        message: String,
    },
}

/// QR code event data
#[derive(Debug, Deserialize)]
pub struct QRCodeEvent {
    pub code: String,
}

/// Message event data
#[derive(Debug, Deserialize)]
pub struct MessageEvent {
    pub from: String,
    pub text: String,
    pub timestamp: i64,
    pub message_id: String,
}

/// Connection status event data
#[derive(Debug, Deserialize)]
pub struct ConnectionStatusEvent {
    pub status: i32,
    pub reason: Option<String>,
}

/// Error event data
#[derive(Debug, Deserialize)]
pub struct ErrorEvent {
    pub code: i32,
    pub message: String,
}
