use std::sync::Arc;

use colored::Colorize;
use tokio::signal;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::{
    core::{
        entities::{ConnectionStatus, LogLevel, MediaSource, MessageContent, WhatsAppEvent},
        errors::{Result, WhatsAppError},
        ports::WhatsAppClientPort,
    },
    infra::whatsapp_adapter::WhatsAppAdapter,
};

/// High-level WhatsApp client interface
pub struct WhatsAppClient {
    adapter: Arc<dyn WhatsAppClientPort + Send + Sync>,
    event_stream: Option<mpsc::UnboundedReceiver<WhatsAppEvent>>,
}

impl WhatsAppClient {
    /// Create a new WhatsApp client
    pub fn new(library_path: &str, db_path: &str) -> Result<Self> {
        let mut adapter = WhatsAppAdapter::new(library_path, db_path)?;
        let event_stream = Some(adapter.event_receiver()?);

        Ok(Self {
            adapter: Arc::new(adapter),
            event_stream,
        })
    }

    /// Connect to WhatsApp
    pub async fn connect(&self) -> Result<()> {
        info!("Connecting to WhatsApp...");
        self.adapter.connect().await?;
        info!("Connection initiated");
        Ok(())
    }

    /// Disconnect from WhatsApp
    pub async fn disconnect(&self) -> Result<()> {
        info!("Disconnecting from WhatsApp...");
        self.adapter.disconnect().await?;
        info!("Disconnected");
        Ok(())
    }

    /// Send a text message (backward compatibility)
    pub async fn send_message(&self, phone_number: &str, text: &str) -> Result<()> {
        let content = MessageContent::Text {
            text: text.to_string(),
            quoted_message_id: None,
            mentioned_numbers: None,
        };
        self.send_message_content(phone_number, &content).await
    }

    /// Send a message with enhanced content (text, image, etc.)
    pub async fn send_message_content(
        &self,
        phone_number: &str,
        content: &MessageContent,
    ) -> Result<()> {
        // Format phone number as JID (add @s.whatsapp.net if not present)
        let jid = if phone_number.contains('@') {
            phone_number.to_string()
        } else {
            format!("{}@s.whatsapp.net", phone_number)
        };

        let json_content = content.to_json();
        if json_content.is_empty() {
            return Err(WhatsAppError::Internal(
                "Failed to serialize message content".to_string(),
            ));
        }

        info!("Sending enhanced message to {}: {:?}", jid, content);

        // For now, use the existing send_message FFI with JSON content
        // This will be enhanced when we add specific media FFI functions
        self.adapter.send_message(&jid, &json_content).await?;
        info!("Enhanced message sent successfully");
        Ok(())
    }

    /// Send an image message with optional caption and MIME type
    pub async fn send_image(
        &self,
        phone_number: &str,
        source: MediaSource,
        caption: Option<String>,
    ) -> Result<()> {
        // Auto-detect MIME type using enhanced detection
        let mime_type = Some(source.detect_mime_type());

        let content = MessageContent::Image {
            source,
            caption,
            quoted_message_id: None,
            mime_type,
        };
        self.send_message_content(phone_number, &content).await
    }

    /// Send an image from a local file path
    pub async fn send_image_from_file(
        &self,
        phone_number: &str,
        file_path: &str,
        caption: Option<String>,
    ) -> Result<()> {
        let source = MediaSource::from_file(file_path)
            .map_err(|e| WhatsAppError::Internal(format!("Failed to read image file: {}", e)))?;
        self.send_image(phone_number, source, caption).await
    }

    /// Send a video message with optional caption
    pub async fn send_video(
        &self,
        phone_number: &str,
        source: MediaSource,
        caption: Option<String>,
        duration: Option<u32>,
    ) -> Result<()> {
        // Auto-detect MIME type for video
        let mime_type = Some(match &source {
            MediaSource::LocalPath { path } => {
                match std::path::Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                {
                    Some("mp4") => "video/mp4".to_string(),
                    Some("avi") => "video/x-msvideo".to_string(),
                    Some("mov") => "video/quicktime".to_string(),
                    Some("mkv") => "video/x-matroska".to_string(),
                    Some("webm") => "video/webm".to_string(),
                    _ => "video/mp4".to_string(), // Default
                }
            }
            _ => "video/mp4".to_string(), // Default for other sources
        });

        let content = MessageContent::Video {
            source,
            caption,
            quoted_message_id: None,
            mime_type,
            duration,
        };
        self.send_message_content(phone_number, &content).await
    }

    /// Send an audio message (music or voice)
    pub async fn send_audio(
        &self,
        phone_number: &str,
        source: MediaSource,
        duration: Option<u32>,
        is_voice: bool,
    ) -> Result<()> {
        // Auto-detect MIME type for audio
        let mime_type = Some(match &source {
            MediaSource::LocalPath { path } => {
                match std::path::Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                {
                    Some("mp3") => "audio/mpeg".to_string(),
                    Some("aac") => "audio/aac".to_string(),
                    Some("ogg") => "audio/ogg".to_string(),
                    Some("wav") => "audio/wav".to_string(),
                    Some("m4a") => "audio/mp4".to_string(),
                    Some("opus") if is_voice => "audio/ogg; codecs=opus".to_string(),
                    _ => {
                        if is_voice {
                            "audio/ogg; codecs=opus".to_string()
                        } else {
                            "audio/mpeg".to_string()
                        }
                    }
                }
            }
            _ => {
                if is_voice {
                    "audio/ogg; codecs=opus".to_string()
                } else {
                    "audio/mpeg".to_string()
                }
            }
        });

        let content = MessageContent::Audio {
            source,
            quoted_message_id: None,
            mime_type,
            duration,
            is_voice,
        };
        self.send_message_content(phone_number, &content).await
    }

    /// Send a voice message (convenience method)
    pub async fn send_voice(
        &self,
        phone_number: &str,
        source: MediaSource,
        duration: Option<u32>,
    ) -> Result<()> {
        self.send_audio(phone_number, source, duration, true).await
    }

    /// Send a document message
    pub async fn send_document(
        &self,
        phone_number: &str,
        source: MediaSource,
        filename: Option<String>,
        caption: Option<String>,
    ) -> Result<()> {
        // Auto-detect MIME type for documents
        let mime_type = Some(match &source {
            MediaSource::LocalPath { path } => {
                match std::path::Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                {
                    Some("pdf") => "application/pdf".to_string(),
                    Some("doc") => "application/msword".to_string(),
                    Some("docx") => {
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                            .to_string()
                    }
                    Some("txt") => "text/plain".to_string(),
                    Some("xlsx") => {
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                            .to_string()
                    }
                    Some("pptx") => {
                        "application/vnd.openxmlformats-officedocument.presentationml.presentation"
                            .to_string()
                    }
                    Some("zip") => "application/zip".to_string(),
                    Some("rar") => "application/vnd.rar".to_string(),
                    _ => "application/octet-stream".to_string(),
                }
            }
            _ => "application/octet-stream".to_string(),
        });

        let content = MessageContent::Document {
            source,
            caption,
            quoted_message_id: None,
            mime_type,
            filename,
        };
        self.send_message_content(phone_number, &content).await
    }

    /// Send a sticker message
    pub async fn send_sticker(&self, phone_number: &str, source: MediaSource) -> Result<()> {
        // Stickers are typically WebP format
        let mime_type = Some(match &source {
            MediaSource::LocalPath { path } => {
                match std::path::Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                {
                    Some("webp") => "image/webp".to_string(),
                    Some("png") => "image/png".to_string(),
                    _ => "image/webp".to_string(), // Default for stickers
                }
            }
            _ => "image/webp".to_string(),
        });

        let content = MessageContent::Sticker { source, mime_type };
        self.send_message_content(phone_number, &content).await
    }

    /// Send an image from bytes
    pub async fn send_image_from_bytes(
        &self,
        phone_number: &str,
        image_data: &[u8],
        caption: Option<String>,
    ) -> Result<()> {
        let source = MediaSource::from_bytes(image_data)
            .map_err(|e| WhatsAppError::Internal(format!("Failed to encode image: {}", e)))?;
        self.send_image(phone_number, source, caption).await
    }

    /// Check if the client is connected
    pub async fn is_connected(&self) -> Result<bool> {
        self.adapter.is_connected().await
    }

    /// Get an async stream of events
    pub fn event_stream(&mut self) -> Option<mpsc::UnboundedReceiver<WhatsAppEvent>> {
        self.event_stream.take()
    }

    /// Run the event loop and handle events with a callback
    /// Includes built-in Ctrl+C handling for graceful shutdown
    pub async fn run_event_loop<F>(&mut self, mut event_handler: F) -> Result<()>
    where
        F: FnMut(WhatsAppEvent) + Send + 'static,
    {
        let mut event_receiver = self.event_stream().ok_or_else(|| {
            WhatsAppError::channel_error("event_stream", "Event stream already taken")
        })?;

        info!("Starting event loop...");
        info!("Press Ctrl+C to gracefully shutdown");

        // Set up Ctrl+C handler
        let ctrl_c = async {
            signal::ctrl_c()
                .await
                .expect("Failed to install Ctrl+C handler");
        };

        tokio::select! {
            // Handle Ctrl+C signal
            _ = ctrl_c => {
                info!("Received Ctrl+C signal, initiating graceful shutdown...");

                // Display beautiful shutdown message
                println!();
                println!("{}", "🛑 Graceful Shutdown Initiated".bright_yellow().bold());
                println!("{}", "═".repeat(50).bright_blue());
                println!("{}", "📱 Disconnecting from WhatsApp...".bright_cyan());

                // Attempt graceful disconnect with timeout
                let disconnect_result = tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    self.disconnect()
                ).await;

                match disconnect_result {
                    Ok(Ok(_)) => {
                        println!("{}", "✅ Successfully disconnected from WhatsApp".bright_green());
                        info!("Disconnect completed successfully");
                    }
                    Ok(Err(e)) => {
                        warn!("Error during disconnect: {}", e);
                        println!("{}", format!("⚠️  Disconnect warning: {}", e).bright_yellow());
                    }
                    Err(_) => {
                        warn!("Disconnect timeout, forcing shutdown");
                        println!("{}", "⚠️  Disconnect timeout, forcing cleanup".bright_yellow());
                    }
                }

                println!("{}", "🔄 Cleaning up resources...".bright_cyan());

                // Give a moment for any final cleanup
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;

                println!("{}", "✨ Shutdown complete. Thank you for using WhatsApp FFI!".bright_green().bold());
                println!("{}", "═".repeat(50).bright_blue());
                println!();

                info!("Graceful shutdown completed");
                return Ok(());
            }

            // Handle WhatsApp events
            result = async {
                while let Some(event) = event_receiver.recv().await {
                    match &event {
                        WhatsAppEvent::QRCode(code) => {
                            info!("QR Code received: {}", code);
                        }
                        WhatsAppEvent::MessageReceived(message) => {
                            info!("Message received from {}: {}", message.from, message.text());
                        }
                        WhatsAppEvent::ConnectionStatusChanged { status, reason } => match status {
                            ConnectionStatus::Connected => info!("Connected to WhatsApp"),
                            ConnectionStatus::Disconnected => {
                                warn!("Disconnected from WhatsApp: {:?}", reason)
                            }
                            ConnectionStatus::Connecting => info!("Connecting to WhatsApp..."),
                            ConnectionStatus::LoggedOut => warn!("Logged out from WhatsApp: {:?}", reason),
                        },
                        WhatsAppEvent::Error { code, message } => {
                            error!("WhatsApp error ({}): {}", code, message);
                        }
                    }

                    // Call user-provided event handler
                    event_handler(event);
                }
                Ok::<(), WhatsAppError>(())
            } => {
                match result {
                    Ok(_) => info!("Event loop ended normally"),
                    Err(e) => error!("Event loop ended with error: {}", e),
                }
            }
        }

        Ok(())
    }

    /// Run the event loop with a simple callback and built-in Ctrl+C handling
    /// This is a convenience method for basic usage
    pub async fn run_with_handler<F>(&mut self, event_handler: F) -> Result<()>
    where
        F: FnMut(WhatsAppEvent) + Send + 'static,
    {
        self.run_event_loop(event_handler).await
    }

    /// Run the event loop with default event logging and Ctrl+C handling
    /// This method provides basic event logging without requiring a custom handler
    pub async fn run_with_default_logging(&mut self) -> Result<()> {
        self.run_event_loop(|event| {
            match event {
                WhatsAppEvent::QRCode(_) => {
                    // QR code display is handled internally by the logging
                }
                WhatsAppEvent::MessageReceived(message) => {
                    println!(
                        "{}",
                        format!("📨 Message from {}: {}", message.from, message.text())
                            .bright_green()
                    );
                }
                WhatsAppEvent::ConnectionStatusChanged { status, .. } => match status {
                    ConnectionStatus::Connected => {
                        println!("{}", "🎉 Connected to WhatsApp!".bright_green().bold());
                    }
                    ConnectionStatus::Disconnected => {
                        println!("{}", "❌ Disconnected from WhatsApp".bright_red());
                    }
                    ConnectionStatus::Connecting => {
                        println!("{}", "🔄 Connecting...".bright_blue());
                    }
                    ConnectionStatus::LoggedOut => {
                        println!("{}", "🚪 Logged out".bright_yellow());
                    }
                },
                WhatsAppEvent::Error { code, message } => {
                    println!(
                        "{}",
                        format!("❌ Error {}: {}", code, message)
                            .bright_red()
                            .bold()
                    );
                }
            }
        })
        .await
    }

    /// Set global log level for all WhatsApp clients
    pub fn set_global_log_level(&self, level: LogLevel) -> Result<()> {
        self.adapter.set_global_log_level(level)
    }

    /// Get current global log level
    pub fn get_global_log_level(&self) -> Result<LogLevel> {
        self.adapter.get_global_log_level()
    }

    /// Set log level for this specific client
    pub fn set_log_level(&self, level: LogLevel) -> Result<()> {
        self.adapter.set_client_log_level(level)
    }

    /// Get log level for this specific client
    pub fn get_log_level(&self) -> Result<LogLevel> {
        self.adapter.get_client_log_level()
    }

    /// Suppress all Go-side logging by setting level to Off
    pub fn suppress_go_logs(&self) -> Result<()> {
        self.set_log_level(LogLevel::Off)
    }

    /// Destroy the client and clean up resources asynchronously
    ///
    /// This method properly cleans up FFI resources without blocking the async runtime.
    /// It should be called when the client is no longer needed to prevent resource leaks.
    pub async fn destroy(&self) -> Result<()> {
        if let Some(adapter) = self.adapter.as_any().downcast_ref::<WhatsAppAdapter>() {
            adapter.destroy_async().await
        } else {
            Err(WhatsAppError::Internal(
                "Unable to downcast adapter for destroy operation".to_string(),
            ))
        }
    }

    /// Check if the client has been destroyed
    pub fn is_destroyed(&self) -> bool {
        if let Some(adapter) = self.adapter.as_any().downcast_ref::<WhatsAppAdapter>() {
            adapter.is_destroyed()
        } else {
            false
        }
    }
}

/// Builder for WhatsApp client configuration
pub struct WhatsAppClientBuilder {
    library_path: Option<String>,
    db_path: Option<String>,
    log_level: Option<LogLevel>,
}

impl WhatsAppClientBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            library_path: None,
            db_path: None,
            log_level: None,
        }
    }

    /// Set the path to the FFI library
    pub fn library_path<P: Into<String>>(mut self, path: P) -> Self {
        self.library_path = Some(path.into());
        self
    }

    /// Set the database path
    pub fn db_path<P: Into<String>>(mut self, path: P) -> Self {
        self.db_path = Some(path.into());
        self
    }

    /// Set the log level for the client
    pub fn with_log_level(mut self, level: LogLevel) -> Self {
        self.log_level = Some(level);
        self
    }

    /// Suppress all Go-side logging
    pub fn suppress_go_logs(mut self) -> Self {
        self.log_level = Some(LogLevel::Off);
        self
    }

    /// Build the WhatsApp client
    pub fn build(self) -> Result<WhatsAppClient> {
        let library_path = self
            .library_path
            .ok_or_else(|| WhatsAppError::Internal("Library path not set".to_string()))?;
        let db_path = self
            .db_path
            .ok_or_else(|| WhatsAppError::Internal("Database path not set".to_string()))?;

        let client = WhatsAppClient::new(&library_path, &db_path)?;

        // Set log level if specified
        if let Some(level) = self.log_level {
            client.set_log_level(level)?;
        }

        Ok(client)
    }
}

impl Default for WhatsAppClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}
