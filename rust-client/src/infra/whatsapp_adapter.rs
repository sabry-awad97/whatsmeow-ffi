use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::mpsc;

use crate::{
    core::{
        entities::{LogLevel, WhatsAppEvent},
        errors::{Result, WhatsAppError},
        ports::{FfiPort, WhatsAppClientPort},
    },
    ffi::bindings::{spawn_event_processor, EventProcessor, FfiBindings},
};

/// Adapter that implements WhatsAppClientPort using FFI bindings
pub struct WhatsAppAdapter {
    ffi: Arc<FfiBindings>,
    handle: usize,
    event_receiver: Option<mpsc::UnboundedReceiver<WhatsAppEvent>>,
    destroyed: std::sync::atomic::AtomicBool,
    _background_processor: Option<tokio::task::JoinHandle<()>>,
}

impl WhatsAppAdapter {
    /// Create a new WhatsApp adapter with optimized event processing
    pub fn new(library_path: &str, db_path: &str) -> Result<Self> {
        let ffi = Arc::new(FfiBindings::load(library_path)?);

        // Create event channel for parsed events
        let (event_sender, event_receiver) = mpsc::unbounded_channel();
        let event_sender = Arc::new(event_sender);

        // Create client with optimized callback that returns raw event receiver
        let (handle, raw_receiver) =
            ffi.create_client_with_callback(db_path, event_sender.clone())?;

        // Create event processor and spawn background processing task
        let (event_processor, _) = EventProcessor::new(event_sender);
        let event_processor = Arc::new(event_processor);
        let background_processor = spawn_event_processor(raw_receiver, event_processor);

        Ok(Self {
            ffi,
            handle,
            event_receiver: Some(event_receiver),
            destroyed: std::sync::atomic::AtomicBool::new(false),
            _background_processor: Some(background_processor),
        })
    }

    /// Create a new WhatsApp adapter with legacy event processing (for compatibility)
    pub fn new_legacy(library_path: &str, db_path: &str) -> Result<Self> {
        let ffi = Arc::new(FfiBindings::load(library_path)?);

        // Create event channel
        let (event_sender, event_receiver) = mpsc::unbounded_channel();
        let event_sender = Arc::new(event_sender);

        // Create client with legacy callback
        let handle = ffi.create_client_with_callback_legacy(db_path, event_sender)?;

        Ok(Self {
            ffi,
            handle,
            event_receiver: Some(event_receiver),
            destroyed: std::sync::atomic::AtomicBool::new(false),
            _background_processor: None,
        })
    }

    /// Get the client handle
    pub fn handle(&self) -> usize {
        self.handle
    }

    /// Take the event receiver (can only be called once)
    pub fn event_receiver(&mut self) -> mpsc::UnboundedReceiver<WhatsAppEvent> {
        self.event_receiver
            .take()
            .expect("Event receiver can only be taken once")
    }

    /// Safely destroy the client handle
    pub fn destroy(&self) {
        if !self
            .destroyed
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            // Only destroy once
            tracing::info!("Destroying WhatsApp client handle {}", self.handle);

            // Use spawn_blocking to avoid blocking the async runtime during cleanup
            let ffi = Arc::clone(&self.ffi);
            let handle = self.handle;

            std::thread::spawn(move || {
                tracing::info!("Calling FFI destroy_client for handle {}", handle);
                let result = ffi.destroy_client(handle);
                match result {
                    Ok(_) => tracing::info!("Successfully destroyed client handle {}", handle),
                    Err(e) => tracing::warn!("Error destroying client handle {}: {}", handle, e),
                }
            })
            .join()
            .unwrap_or_else(|e| {
                tracing::error!("Thread panic during client destruction: {:?}", e);
            });

            tracing::info!("Client handle {} destruction completed", self.handle);
        }
    }
}

#[async_trait]
impl WhatsAppClientPort for WhatsAppAdapter {
    async fn connect(&self) -> Result<()> {
        // Run FFI call in blocking task to avoid blocking async runtime
        let ffi = Arc::clone(&self.ffi);
        let handle = self.handle;

        tokio::task::spawn_blocking(move || ffi.connect(handle))
            .await
            .map_err(|e| WhatsAppError::Internal(format!("Task join error: {}", e)))?
    }

    async fn disconnect(&self) -> Result<()> {
        tracing::info!("Disconnecting WhatsApp client handle {}", self.handle);

        let ffi = Arc::clone(&self.ffi);
        let handle = self.handle;

        let result = tokio::task::spawn_blocking(move || {
            tracing::info!("Calling FFI disconnect for handle {}", handle);
            ffi.disconnect(handle)
        })
        .await
        .map_err(|e| WhatsAppError::Internal(format!("Task join error: {}", e)))?;

        match &result {
            Ok(_) => tracing::info!("Successfully disconnected client handle {}", self.handle),
            Err(e) => tracing::warn!("Error disconnecting client handle {}: {}", self.handle, e),
        }

        // After disconnect attempt, destroy the client handle
        // This ensures cleanup even if disconnect failed
        self.destroy();

        result
    }

    async fn send_message(&self, jid: &str, text: &str) -> Result<()> {
        let ffi = Arc::clone(&self.ffi);
        let handle = self.handle;
        let jid = jid.to_string();
        let text = text.to_string();

        tokio::task::spawn_blocking(move || ffi.send_message(handle, &jid, &text))
            .await
            .map_err(|e| WhatsAppError::Internal(format!("Task join error: {}", e)))?
    }

    async fn is_connected(&self) -> Result<bool> {
        let ffi = Arc::clone(&self.ffi);
        let handle = self.handle;

        tokio::task::spawn_blocking(move || ffi.is_connected(handle))
            .await
            .map_err(|e| WhatsAppError::Internal(format!("Task join error: {}", e)))?
    }

    fn has_events(&self) -> bool {
        self.event_receiver.is_some()
    }

    fn set_global_log_level(&self, level: LogLevel) -> Result<()> {
        self.ffi.set_global_log_level(level)
    }

    fn get_global_log_level(&self) -> Result<LogLevel> {
        self.ffi.get_global_log_level()
    }

    fn set_client_log_level(&self, level: LogLevel) -> Result<()> {
        self.ffi.set_client_log_level(self.handle, level)
    }

    fn get_client_log_level(&self) -> Result<LogLevel> {
        self.ffi.get_client_log_level(self.handle)
    }
}

impl Drop for WhatsAppAdapter {
    fn drop(&mut self) {
        tracing::info!("Dropping WhatsAppAdapter with handle {}", self.handle);
        // Use the safe destroy method
        self.destroy();
        tracing::info!("WhatsAppAdapter drop completed for handle {}", self.handle);
    }
}
