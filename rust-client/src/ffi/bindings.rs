use std::{
    ffi::{CStr, CString},
    os::raw::{c_char, c_int, c_void},
    ptr,
    sync::Arc,
};

use libloading::{Library, Symbol};
use tokio::sync::mpsc;

use crate::core::{
    entities::{
        ConnectionStatusEvent, ErrorEvent, LogLevel, MessageEvent, QRCodeEvent, WhatsAppEvent,
    },
    errors::{Result, WhatsAppError},
    ports::FfiPort,
};

use super::types::*;

/// FFI bindings for the WhatsApp shared library
pub struct FfiBindings {
    _library: Library,
    create_client: Symbol<'static, CreateClientFn>,
    connect: Symbol<'static, ConnectFn>,
    disconnect: Symbol<'static, DisconnectFn>,
    send_message: Symbol<'static, SendMessageFn>,
    is_connected: Symbol<'static, IsConnectedFn>,
    destroy_client: Symbol<'static, DestroyClientFn>,
    get_error_message: Symbol<'static, GetErrorMessageFn>,
    free_string: Symbol<'static, FreeStringFn>,
    set_log_level: Symbol<'static, SetLogLevelFn>,
    get_log_level: Symbol<'static, GetLogLevelFn>,
    set_client_log_level: Symbol<'static, SetClientLogLevelFn>,
    get_client_log_level: Symbol<'static, GetClientLogLevelFn>,
}

impl FfiBindings {
    /// Load the FFI library from the specified path
    #[allow(clippy::missing_transmute_annotations)]
    pub fn load(library_path: &str) -> Result<Self> {
        unsafe {
            let library = Library::new(library_path)?;

            // Leak the library to make symbols have 'static lifetime
            let library = Box::leak(Box::new(library));

            // Load all function symbols
            let create_client: Symbol<'_, _> =
                library.get::<CreateClientFn>(b"whatsapp_create_client")?;
            let connect = library.get::<ConnectFn>(b"whatsapp_connect")?;
            let disconnect = library.get::<DisconnectFn>(b"whatsapp_disconnect")?;
            let send_message = library.get::<SendMessageFn>(b"whatsapp_send_message")?;
            let is_connected = library.get::<IsConnectedFn>(b"whatsapp_is_connected")?;
            let destroy_client = library.get::<DestroyClientFn>(b"whatsapp_destroy_client")?;
            let get_error_message =
                library.get::<GetErrorMessageFn>(b"whatsapp_get_error_message")?;
            let free_string = library.get::<FreeStringFn>(b"whatsapp_free_string")?;

            // Load logging functions
            let set_log_level = library.get::<SetLogLevelFn>(b"whatsapp_set_log_level")?;
            let get_log_level = library.get::<GetLogLevelFn>(b"whatsapp_get_log_level")?;
            let set_client_log_level =
                library.get::<SetClientLogLevelFn>(b"whatsapp_set_client_log_level")?;
            let get_client_log_level =
                library.get::<GetClientLogLevelFn>(b"whatsapp_get_client_log_level")?;

            Ok(Self {
                _library: ptr::read(library),
                create_client: std::mem::transmute(create_client.into_raw()),
                connect: std::mem::transmute(connect.into_raw()),
                disconnect: std::mem::transmute(disconnect.into_raw()),
                send_message: std::mem::transmute(send_message.into_raw()),
                is_connected: std::mem::transmute(is_connected.into_raw()),
                destroy_client: std::mem::transmute(destroy_client.into_raw()),
                get_error_message: std::mem::transmute(get_error_message.into_raw()),
                free_string: std::mem::transmute(free_string.into_raw()),
                set_log_level: std::mem::transmute(set_log_level.into_raw()),
                get_log_level: std::mem::transmute(get_log_level.into_raw()),
                set_client_log_level: std::mem::transmute(set_client_log_level.into_raw()),
                get_client_log_level: std::mem::transmute(get_client_log_level.into_raw()),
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
            .map_err(|_| WhatsAppError::InvalidJid("Invalid JID string".to_string()))?;
        let text_cstr = CString::new(text)
            .map_err(|_| WhatsAppError::Internal("Invalid text string".to_string()))?;

        unsafe {
            let result = (self.send_message)(handle, jid_cstr.as_ptr(), text_cstr.as_ptr());
            if result != 0 {
                return Err(WhatsAppError::from(result));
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

/// Event callback function called from C
unsafe extern "C" fn event_callback(
    event_type: c_int,
    data: *const c_char,
    user_data: *mut c_void,
) {
    if user_data.is_null() || data.is_null() {
        return;
    }

    // Reconstruct the sender from user data
    let sender = unsafe { &*(user_data as *const Arc<mpsc::UnboundedSender<WhatsAppEvent>>) };

    // Convert C string to Rust string
    let data_str = match unsafe { CStr::from_ptr(data).to_str() } {
        Ok(s) => s,
        Err(_) => return,
    };

    // Parse event based on type
    let event = match event_type {
        1 => {
            // QR_CODE
            match serde_json::from_str::<QRCodeEvent>(data_str) {
                Ok(qr_event) => WhatsAppEvent::QRCode(qr_event.code),
                Err(_) => return,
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
                Err(_) => return,
            }
        }
        3 => {
            // CONNECTION_STATUS
            match serde_json::from_str::<ConnectionStatusEvent>(data_str) {
                Ok(status_event) => WhatsAppEvent::ConnectionStatusChanged {
                    status: status_event.status.into(),
                    reason: status_event.reason,
                },
                Err(_) => return,
            }
        }
        4 => {
            // ERROR
            match serde_json::from_str::<ErrorEvent>(data_str) {
                Ok(error_event) => WhatsAppEvent::Error {
                    code: error_event.code,
                    message: error_event.message,
                },
                Err(_) => return,
            }
        }
        _ => return,
    };

    // Send event through channel (ignore send errors)
    let _ = sender.send(event);
}

impl FfiBindings {
    /// Set global log level
    pub fn set_global_log_level(&self, level: LogLevel) -> Result<()> {
        let result = unsafe { (self.set_log_level)(level as c_int) };
        if result == 0 {
            Ok(())
        } else {
            Err(WhatsAppError::Internal(format!(
                "Failed to set global log level: error code {}",
                result
            )))
        }
    }

    /// Get global log level
    pub fn get_global_log_level(&self) -> Result<LogLevel> {
        let result = unsafe { (self.get_log_level)() };
        LogLevel::from_i32(result).ok_or_else(|| {
            WhatsAppError::Internal(format!("Invalid log level returned: {}", result))
        })
    }

    /// Set client-specific log level
    pub fn set_client_log_level(&self, handle: usize, level: LogLevel) -> Result<()> {
        let result = unsafe { (self.set_client_log_level)(handle, level as c_int) };
        if result == 0 {
            Ok(())
        } else {
            Err(WhatsAppError::Internal(format!(
                "Failed to set client log level: error code {}",
                result
            )))
        }
    }

    /// Get client-specific log level
    pub fn get_client_log_level(&self, handle: usize) -> Result<LogLevel> {
        let result = unsafe { (self.get_client_log_level)(handle) };
        if result < 0 {
            return Err(WhatsAppError::Internal(format!(
                "Failed to get client log level: error code {}",
                result
            )));
        }
        LogLevel::from_i32(result).ok_or_else(|| {
            WhatsAppError::Internal(format!("Invalid log level returned: {}", result))
        })
    }
}
