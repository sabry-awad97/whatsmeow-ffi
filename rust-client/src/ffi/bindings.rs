use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::{
    ffi::{CStr, CString},
    os::raw::{c_char, c_int, c_void},
    sync::Arc,
};

use libloading::{Library, Symbol};
use tokio::sync::mpsc;
use tracing;

use crate::core::{
    entities::{
        ConnectionStatusEvent, ErrorEvent, LogLevel, MessageEvent, QRCodeEvent, WhatsAppEvent,
    },
    errors::{Result, WhatsAppError},
    ports::FfiPort,
};

use super::types::*;

/// FFI bindings for the WhatsApp shared library with safe memory management
pub struct FfiBindings {
    // Use ManuallyDrop to control when the library is dropped
    _library: ManuallyDrop<Library>,
    // Function pointers stored safely without transmute
    create_client: CreateClientFn,
    connect: ConnectFn,
    disconnect: DisconnectFn,
    send_message: SendMessageFn,
    is_connected: IsConnectedFn,
    destroy_client: DestroyClientFn,
    get_error_message: GetErrorMessageFn,
    free_string: FreeStringFn,
    set_log_level: SetLogLevelFn,
    get_log_level: GetLogLevelFn,
    set_client_log_level: SetClientLogLevelFn,
    get_client_log_level: GetClientLogLevelFn,
}

impl FfiBindings {
    /// Load the FFI library from the specified path with safe memory management
    pub fn load(library_path: &str) -> Result<Self> {
        unsafe {
            let library = Library::new(library_path)?;

            // Load all function symbols and convert to function pointers safely
            let create_client: Symbol<'_, _> = library
                .get::<CreateClientFn>(b"whatsapp_create_client")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_create_client"))?;
            let connect = library
                .get::<ConnectFn>(b"whatsapp_connect")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_connect"))?;
            let disconnect = library
                .get::<DisconnectFn>(b"whatsapp_disconnect")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_disconnect"))?;
            let send_message = library
                .get::<SendMessageFn>(b"whatsapp_send_message")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_send_message"))?;
            let is_connected = library
                .get::<IsConnectedFn>(b"whatsapp_is_connected")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_is_connected"))?;
            let destroy_client = library
                .get::<DestroyClientFn>(b"whatsapp_destroy_client")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_destroy_client"))?;
            let get_error_message = library
                .get::<GetErrorMessageFn>(b"whatsapp_get_error_message")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_get_error_message"))?;
            let free_string = library
                .get::<FreeStringFn>(b"whatsapp_free_string")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_free_string"))?;

            // Load logging functions
            let set_log_level = library
                .get::<SetLogLevelFn>(b"whatsapp_set_log_level")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_set_log_level"))?;
            let get_log_level = library
                .get::<GetLogLevelFn>(b"whatsapp_get_log_level")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_get_log_level"))?;
            let set_client_log_level = library
                .get::<SetClientLogLevelFn>(b"whatsapp_set_client_log_level")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_set_client_log_level"))?;
            let get_client_log_level = library
                .get::<GetClientLogLevelFn>(b"whatsapp_get_client_log_level")
                .map_err(|_| WhatsAppError::symbol_not_found("whatsapp_get_client_log_level"))?;

            // Convert symbols to function pointers safely
            // This is safe because we keep the library alive with ManuallyDrop
            let create_client_fn = *create_client.deref();
            let connect_fn = *connect.deref();
            let disconnect_fn = *disconnect.deref();
            let send_message_fn = *send_message.deref();
            let is_connected_fn = *is_connected.deref();
            let destroy_client_fn = *destroy_client.deref();
            let get_error_message_fn = *get_error_message.deref();
            let free_string_fn = *free_string.deref();
            let set_log_level_fn = *set_log_level.deref();
            let get_log_level_fn = *get_log_level.deref();
            let set_client_log_level_fn = *set_client_log_level.deref();
            let get_client_log_level_fn = *get_client_log_level.deref();

            Ok(Self {
                // Use ManuallyDrop to prevent automatic cleanup
                _library: ManuallyDrop::new(library),
                // Store function pointers directly without transmute
                create_client: create_client_fn,
                connect: connect_fn,
                disconnect: disconnect_fn,
                send_message: send_message_fn,
                is_connected: is_connected_fn,
                destroy_client: destroy_client_fn,
                get_error_message: get_error_message_fn,
                free_string: free_string_fn,
                set_log_level: set_log_level_fn,
                get_log_level: get_log_level_fn,
                set_client_log_level: set_client_log_level_fn,
                get_client_log_level: get_client_log_level_fn,
            })
        }
    }

    /// Create a new client with event callback
    pub fn create_client_with_callback(
        &self,
        db_path: &str,
        event_sender: Arc<mpsc::UnboundedSender<WhatsAppEvent>>,
    ) -> Result<usize> {
        let db_path_cstr = CString::new(db_path)
            .map_err(|_| WhatsAppError::Internal("Invalid db_path string".to_string()))?;

        // Box the sender to pass as user data
        let user_data = Box::into_raw(Box::new(event_sender)) as *mut c_void;

        unsafe {
            let handle = (self.create_client)(db_path_cstr.as_ptr(), event_callback, user_data);

            if handle == 0 {
                // Clean up user data on failure
                let _ = Box::from_raw(user_data as *mut Arc<mpsc::UnboundedSender<WhatsAppEvent>>);
                return Err(WhatsAppError::Internal(
                    "Failed to create client".to_string(),
                ));
            }

            Ok(handle)
        }
    }

    /// Get error message for an error code
    pub fn get_error_message(&self, error_code: i32) -> String {
        unsafe {
            let msg_ptr = (self.get_error_message)(error_code);
            if msg_ptr.is_null() {
                return "Unknown error".to_string();
            }

            let cstr = CStr::from_ptr(msg_ptr);
            let result = cstr.to_string_lossy().to_string();
            (self.free_string)(msg_ptr);
            result
        }
    }
}

impl FfiPort for FfiBindings {
    fn create_client(&self, _db_path: &str) -> Result<usize> {
        // This method is not used directly; use create_client_with_callback instead
        Err(WhatsAppError::Internal(
            "Use create_client_with_callback instead".to_string(),
        ))
    }

    fn connect(&self, handle: usize) -> Result<()> {
        unsafe {
            let result = (self.connect)(handle);
            if result != 0 {
                let _error_msg = self.get_error_message(result);
                return Err(WhatsAppError::from(result));
            }
            Ok(())
        }
    }

    fn disconnect(&self, handle: usize) -> Result<()> {
        unsafe {
            let result = (self.disconnect)(handle);
            if result != 0 {
                return Err(WhatsAppError::from(result));
            }
            Ok(())
        }
    }

    fn send_message(&self, handle: usize, jid: &str, text: &str) -> Result<()> {
        let jid_cstr = CString::new(jid)
            .map_err(|_| WhatsAppError::invalid_jid(jid, "Contains null bytes"))?;
        let text_cstr = CString::new(text).map_err(|_| {
            WhatsAppError::Internal("Invalid text string - contains null bytes".to_string())
        })?;

        unsafe {
            let result = (self.send_message)(handle, jid_cstr.as_ptr(), text_cstr.as_ptr());
            if result != 0 {
                let error_msg = self.get_error_message(result);
                return Err(WhatsAppError::send_failed(jid, error_msg));
            }
            Ok(())
        }
    }

    fn is_connected(&self, handle: usize) -> Result<bool> {
        unsafe {
            let result = (self.is_connected)(handle);
            Ok(result != 0)
        }
    }

    fn destroy_client(&self, handle: usize) -> Result<()> {
        unsafe {
            let result = (self.destroy_client)(handle);
            if result != 0 {
                return Err(WhatsAppError::from(result));
            }
            Ok(())
        }
    }
}

/// Event callback function called from C with panic safety and bounds checking
unsafe extern "C" fn event_callback(
    event_type: c_int,
    data: *const c_char,
    user_data: *mut c_void,
) {
    // Add panic boundary to prevent panics from propagating to C
    let result = std::panic::catch_unwind(|| {
        // Validate inputs first
        if user_data.is_null() {
            tracing::warn!("event_callback: Null user_data pointer received");
            return;
        }

        if data.is_null() {
            tracing::warn!("event_callback: Null data pointer received");
            return;
        }

        // Bounds check event_type - only accept valid event types (1-4)
        if !(1..=4).contains(&event_type) {
            tracing::warn!("event_callback: Invalid event_type: {}", event_type);
            return;
        }

        // Safe processing with proper error handling
        process_event_safely(event_type, data, user_data);
    });

    if let Err(panic_info) = result {
        // Log panic but don't propagate to C - this is critical for FFI safety
        let panic_details = if let Some(s) = panic_info.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = panic_info.downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic".to_string()
        };

        tracing::error!("Panic caught in event_callback: {}", panic_details);
        // In production, you might want to report this to a monitoring system
        // For now, we just log it and continue
    }
}

/// Internal function to safely process events with proper error handling
fn process_event_safely(event_type: c_int, data: *const c_char, user_data: *mut c_void) {
    // Reconstruct the sender from user data with additional safety checks
    let sender = unsafe {
        // Additional validation: ensure the pointer is properly aligned
        if (user_data as usize) % std::mem::align_of::<Arc<mpsc::UnboundedSender<WhatsAppEvent>>>()
            != 0
        {
            tracing::error!("event_callback: Misaligned user_data pointer");
            return;
        }
        &*(user_data as *const Arc<mpsc::UnboundedSender<WhatsAppEvent>>)
    };

    // Convert C string to Rust string with better error handling
    let data_str = match unsafe { CStr::from_ptr(data).to_str() } {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("event_callback: Failed to convert C string to UTF-8: {}", e);
            return;
        }
    };

    // Parse event based on type with improved error reporting
    let event = match event_type {
        1 => {
            // QR_CODE
            match serde_json::from_str::<QRCodeEvent>(data_str) {
                Ok(qr_event) => WhatsAppEvent::QRCode(qr_event.code),
                Err(e) => {
                    tracing::warn!("event_callback: Failed to parse QR code event: {}", e);
                    return;
                }
            }
        }
        2 => {
            // MESSAGE_RECEIVED
            match serde_json::from_str::<MessageEvent>(data_str) {
                Ok(msg_event) => {
                    let message = crate::core::entities::Message {
                        from: msg_event.from,
                        message_type: msg_event.message_type,
                        timestamp: msg_event.timestamp,
                        message_id: msg_event.message_id,
                    };
                    WhatsAppEvent::MessageReceived(Box::new(message))
                }
                Err(e) => {
                    tracing::warn!("event_callback: Failed to parse message event: {}", e);
                    return;
                }
            }
        }
        3 => {
            // CONNECTION_STATUS
            match serde_json::from_str::<ConnectionStatusEvent>(data_str) {
                Ok(status_event) => WhatsAppEvent::ConnectionStatusChanged {
                    status: status_event.status.into(),
                    reason: status_event.reason,
                },
                Err(e) => {
                    tracing::warn!(
                        "event_callback: Failed to parse connection status event: {}",
                        e
                    );
                    return;
                }
            }
        }
        4 => {
            // ERROR
            match serde_json::from_str::<ErrorEvent>(data_str) {
                Ok(error_event) => WhatsAppEvent::Error {
                    code: error_event.code,
                    message: error_event.message,
                },
                Err(e) => {
                    tracing::warn!("event_callback: Failed to parse error event: {}", e);
                    return;
                }
            }
        }
        _ => {
            // This should never happen due to bounds checking above, but keep for safety
            tracing::error!(
                "event_callback: Unexpected event_type after bounds check: {}",
                event_type
            );
            return;
        }
    };

    // Send event through channel with better error handling
    if let Err(e) = sender.send(event) {
        tracing::warn!(
            "event_callback: Failed to send event through channel: {}",
            e
        );
        // Channel is likely closed, but this is not a critical error for the callback
    }
}

impl FfiBindings {
    /// Set global log level
    pub fn set_global_log_level(&self, level: LogLevel) -> Result<()> {
        let result = unsafe { (self.set_log_level)(level as c_int) };
        if result == 0 {
            Ok(())
        } else {
            Err(WhatsAppError::ffi_call_failed(
                result,
                format!("Failed to set global log level to {:?}", level),
            ))
        }
    }

    /// Get global log level
    pub fn get_global_log_level(&self) -> Result<LogLevel> {
        let result = unsafe { (self.get_log_level)() };
        LogLevel::from_i32(result).ok_or_else(|| WhatsAppError::InvalidLogLevel { level: result })
    }

    /// Set client-specific log level
    pub fn set_client_log_level(&self, handle: usize, level: LogLevel) -> Result<()> {
        let result = unsafe { (self.set_client_log_level)(handle, level as c_int) };
        if result == 0 {
            Ok(())
        } else {
            Err(WhatsAppError::ffi_call_failed(
                result,
                format!(
                    "Failed to set client log level to {:?} for handle {}",
                    level, handle
                ),
            ))
        }
    }

    /// Get client-specific log level
    pub fn get_client_log_level(&self, handle: usize) -> Result<LogLevel> {
        let result = unsafe { (self.get_client_log_level)(handle) };
        if result < 0 {
            return Err(WhatsAppError::ffi_call_failed(
                result,
                format!("Failed to get client log level for handle {}", handle),
            ));
        }
        LogLevel::from_i32(result).ok_or_else(|| WhatsAppError::InvalidLogLevel { level: result })
    }
}

/// Implement Drop for safe cleanup of the library
impl Drop for FfiBindings {
    fn drop(&mut self) {
        // Manually drop the library to ensure proper cleanup
        // This is safe because we control the lifetime
        unsafe {
            ManuallyDrop::drop(&mut self._library);
        }
        tracing::debug!("FfiBindings: Library safely dropped");
    }
}
