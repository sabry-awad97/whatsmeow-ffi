use std::io::{self, Write};
use tracing::Level;

use whatsapp_ffi_client::{ConnectionStatus, WhatsAppClient, WhatsAppEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    // Determine library path based on platform
    let library_path = if cfg!(target_os = "windows") {
        "../go-lib/whatsapp_ffi.dll"
    } else if cfg!(target_os = "macos") {
        "../go-lib/libwhatsapp_ffi.dylib"
    } else {
        "../go-lib/libwhatsapp_ffi.so"
    };

    // Create WhatsApp client
    let mut client = WhatsAppClient::new(library_path, "./whatsapp_advanced.db")?;

    // Connect to WhatsApp
    client.connect().await?;

    // Get event stream for manual handling
    let mut event_stream = client.event_stream().ok_or("Failed to get event stream")?;

    // Spawn a task to handle user input
    // Note: In a real implementation, you'd need Arc<Mutex<WhatsAppClient>> for sharing
    // For this example, we'll comment out the clone functionality
    // let client_clone = client.clone();
    tokio::spawn(async move {
        loop {
            print!("Enter command (send <phone> <message> | quit): ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_err() {
                break;
            }

            let input = input.trim();
            if input == "quit" {
                break;
            }

            if let Some(send_cmd) = input.strip_prefix("send ") {
                let parts: Vec<&str> = send_cmd.splitn(2, ' ').collect();
                if parts.len() == 2 {
                    let phone = parts[0];
                    let message = parts[1];

                    // Note: In real implementation, you'd need proper async handling here
                    println!("Would send '{}' to {}", message, phone);
                    // if let Err(e) = client_clone.send_message(phone, message).await {
                    //     eprintln!("Failed to send message: {}", e);
                    // }
                } else {
                    println!("Usage: send <phone> <message>");
                }
            } else {
                println!("Unknown command. Use 'send <phone> <message>' or 'quit'");
            }
        }
    });

    // Handle events manually
    while let Some(event) = event_stream.recv().await {
        match event {
            WhatsAppEvent::QRCode(code) => {
                println!("\n🔗 QR Code for WhatsApp login:");
                println!("{}", code);
                println!("Scan this with your WhatsApp mobile app\n");
            }
            WhatsAppEvent::MessageReceived(message) => {
                println!("\n📨 Message from {}: {}", message.from, message.text());
                println!("Timestamp: {}", message.timestamp);
                println!("Message ID: {}\n", message.message_id);
            }
            WhatsAppEvent::ConnectionStatusChanged { status, reason } => match status {
                ConnectionStatus::Connected => {
                    println!("\n✅ Successfully connected to WhatsApp!");
                    println!("You can now send messages using: send <phone> <message>\n");
                }
                ConnectionStatus::Disconnected => {
                    println!("\n❌ Disconnected from WhatsApp");
                    if let Some(reason) = reason {
                        println!("Reason: {}", reason);
                    }
                    println!();
                }
                ConnectionStatus::Connecting => {
                    println!("\n🔄 Connecting to WhatsApp...\n");
                }
                ConnectionStatus::LoggedOut => {
                    println!("\n🚪 Logged out from WhatsApp");
                    if let Some(reason) = reason {
                        println!("Reason: {}", reason);
                    }
                    println!("You'll need to scan the QR code again\n");
                }
            },
            WhatsAppEvent::Error { code, message } => {
                eprintln!("\n❌ WhatsApp Error (code {}): {}\n", code, message);
            }
        }
    }

    println!("Event stream ended. Disconnecting...");
    client.disconnect().await?;

    Ok(())
}
