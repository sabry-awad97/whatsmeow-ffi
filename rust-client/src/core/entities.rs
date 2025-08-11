use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

/// Represents logging levels for the WhatsApp FFI library
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum LogLevel {
    Off = 0,
    Error = 1,
    Warn = 2,
    #[default]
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

/// Represents different types of WhatsApp messages
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum MessageType {
    Text {
        text: String,
    },
    Image {
        caption: Option<String>,
        media_info: MediaInfo,
    },
    Video {
        caption: Option<String>,
        media_info: MediaInfo,
    },
    Audio {
        media_info: MediaInfo,
        is_voice: bool,
    },
    Document {
        caption: Option<String>,
        media_info: MediaInfo,
        filename: Option<String>,
    },
    Sticker {
        media_info: MediaInfo,
    },
}

/// Media information for non-text messages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub mime_type: String,
    pub file_size: Option<u64>,
    pub file_sha256: Option<String>,
    pub file_enc_sha256: Option<String>,
    pub media_key: Option<String>,
    pub direct_path: Option<String>,
    pub url: Option<String>,
    pub thumbnail: Option<Vec<u8>>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration: Option<u32>, // For audio/video in seconds
}

/// Represents a WhatsApp message with enhanced media support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub from: String,
    pub message_type: MessageType,
    pub timestamp: i64,
    pub message_id: String,
}

impl Message {
    /// Create a new text message (backward compatibility)
    pub fn new_text(from: String, text: String, timestamp: i64, message_id: String) -> Self {
        Self {
            from,
            message_type: MessageType::Text { text },
            timestamp,
            message_id,
        }
    }

    /// Get text content if this is a text message (backward compatibility)
    pub fn text(&self) -> String {
        match &self.message_type {
            MessageType::Text { text } => text.clone(),
            MessageType::Image { caption, .. }
            | MessageType::Video { caption, .. }
            | MessageType::Document { caption, .. } => {
                caption.clone().unwrap_or_else(|| "[Media]".to_string())
            }
            MessageType::Audio { is_voice, .. } => {
                if *is_voice {
                    "[Voice Message]".to_string()
                } else {
                    "[Audio]".to_string()
                }
            }
            MessageType::Sticker { .. } => "[Sticker]".to_string(),
        }
    }

    /// Get caption if this message type supports captions
    pub fn caption(&self) -> Option<&str> {
        match &self.message_type {
            MessageType::Image { caption, .. }
            | MessageType::Video { caption, .. }
            | MessageType::Document { caption, .. } => caption.as_deref(),
            _ => None,
        }
    }

    /// Check if this is a media message
    pub fn is_media(&self) -> bool {
        !matches!(self.message_type, MessageType::Text { .. })
    }

    /// Get media info if this is a media message
    pub fn media_info(&self) -> Option<&MediaInfo> {
        match &self.message_type {
            MessageType::Image { media_info, .. }
            | MessageType::Video { media_info, .. }
            | MessageType::Audio { media_info, .. }
            | MessageType::Document { media_info, .. }
            | MessageType::Sticker { media_info, .. } => Some(media_info),
            MessageType::Text { .. } => None,
        }
    }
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
    MessageReceived(Box<Message>),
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEvent {
    pub from: String,
    pub message_type: crate::core::entities::MessageType,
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

// Enhanced message sending structures
const MAX_IMAGE_SIZE: usize = 16 * 1024 * 1024; // 16MB limit

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "source_type", content = "source")]
pub enum ImageSource {
    #[serde(rename = "local_path")]
    LocalPath { path: String },
    #[serde(rename = "remote_url")]
    RemoteUrl { url: String },
    #[serde(rename = "base64")]
    Base64 { data: String },
}

impl ImageSource {
    fn validate_size(data: &[u8]) -> Result<(), String> {
        if data.len() > MAX_IMAGE_SIZE {
            return Err(format!(
                "Image size {} exceeds maximum allowed size of {}",
                data.len(),
                MAX_IMAGE_SIZE
            ));
        }
        Ok(())
    }

    pub fn from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        tracing::debug!(path = %path.display(), "Reading image from file");

        match std::fs::read(path) {
            Ok(data) => Self::from_bytes(&data).map_err(|e| {
                tracing::error!(
                    error = %e,
                    path = %path.display(),
                    "Failed to encode image bytes"
                );
                std::io::Error::new(std::io::ErrorKind::InvalidData, e)
            }),
            Err(e) => {
                tracing::error!(
                    error = %e,
                    path = %path.display(),
                    "Failed to read image file"
                );
                Err(e)
            }
        }
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        Self::validate_size(data)?;
        let encoded = BASE64.encode(data);
        tracing::debug!(
            original_size = data.len(),
            encoded_size = encoded.len(),
            "Encoded image bytes to base64"
        );
        Ok(Self::Base64 { data: encoded })
    }

    /// Detect MIME type from image data
    pub fn detect_mime_type(data: &[u8]) -> String {
        if data.len() >= 8 {
            // PNG signature
            if data.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
                return "image/png".to_string();
            }
            // JPEG signature
            if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return "image/jpeg".to_string();
            }
            // WebP signature
            if data.len() >= 12
                && data[0..4] == [0x52, 0x49, 0x46, 0x46]
                && data[8..12] == [0x57, 0x45, 0x42, 0x50]
            {
                return "image/webp".to_string();
            }
            // GIF signature
            if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
                return "image/gif".to_string();
            }
        }
        "application/octet-stream".to_string() // Default fallback
    }

    /// Detect MIME type from file extension
    pub fn detect_mime_type_from_path(path: &std::path::Path) -> String {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("png") => "image/png".to_string(),
            Some("jpg") | Some("jpeg") => "image/jpeg".to_string(),
            Some("webp") => "image/webp".to_string(),
            Some("gif") => "image/gif".to_string(),
            Some("bmp") => "image/bmp".to_string(),
            Some("tiff") | Some("tif") => "image/tiff".to_string(),
            _ => "application/octet-stream".to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum MessageContent {
    #[serde(rename = "Text")]
    Text {
        text: String,
        quoted_message_id: Option<String>,
        mentioned_numbers: Option<Vec<String>>,
    },
    #[serde(rename = "Image")]
    Image {
        #[serde(flatten)]
        source: ImageSource,
        caption: Option<String>,
        quoted_message_id: Option<String>,
        mime_type: Option<String>,
    },
}

impl MessageContent {
    pub fn to_json(&self) -> String {
        match serde_json::to_string(self) {
            Ok(json) => {
                tracing::debug!(
                    message_type = match self {
                        MessageContent::Text { .. } => "text",
                        MessageContent::Image { .. } => "image",
                    },
                    json_length = json.len(),
                    "Serialized message content"
                );
                json
            }
            Err(e) => {
                tracing::error!(error = %e, "Failed to serialize message content");
                String::new()
            }
        }
    }
}
