pub mod core;
pub mod ffi;
pub mod infra;
pub mod interface;

pub use core::{
    entities::{ConnectionStatus, Message, WhatsAppEvent},
    errors::WhatsAppError,
};
pub use interface::{WhatsAppClient, WhatsAppClientBuilder};
