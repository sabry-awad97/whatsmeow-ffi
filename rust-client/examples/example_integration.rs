use std::io::{self, Write};
use tracing::Level;

// This would be: use whatsapp_ffi_client::*; in a real project
use whatsapp_ffi_client::{ConnectionStatus, WhatsAppClient, WhatsAppError, WhatsAppEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🚀 WhatsApp FFI Integration Example");
    println!("===================================\n");

    // Determine library path based on platform
    let library_path = if cfg!(target_os = "windows") {
        "./go-lib/whatsapp_ffi.dll"
    } else if cfg!(target_os = "macos") {
        "./go-lib/libwhatsapp_ffi.dylib"
    } else {
        "./go-lib/libwhatsapp_ffi.so"
    };

    println!("📚 Loading FFI library: {}", library_path);

    // Create WhatsApp client
    let mut client = match WhatsAppClient::new(library_path, "./whatsapp_example.db") {
        Ok(client) => {
            println!("✅ WhatsApp client created successfully");
            client
        }
        Err(e) => {
            eprintln!("❌ Failed to create WhatsApp client: {}", e);
            eprintln!("💡 Make sure you've built the Go library first:");
            eprintln!("   cd go-lib && ./build.sh  # or build.bat on Windows");
            return Err(e.into());
        }
    };

    // Connect to WhatsApp
    println!("🔌 Connecting to WhatsApp...");
    if let Err(e) = client.connect().await {
        eprintln!("❌ Failed to connect: {}", e);
        return Err(e.into());
    }

    // Get event stream for handling events
    let mut event_stream = client.event_stream().ok_or("Failed to get event stream")?;

    // Spawn a task to handle user input for sending messages
    tokio::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        loop {
            print!("\n💬 Enter command (send <phone> <message> | status | quit): ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_err() {
                break;
            }

            let input = input.trim();

            match input {
                "quit" => {
                    println!("👋 Goodbye!");
                    std::process::exit(0);
                }
                "status" => {
                    // Note: In a real implementation, you'd need to share the client
                    // between tasks using Arc<Mutex<>> or channels
                    println!("📊 Status check requested (not implemented in this example)");
                }
                _ if input.starts_with("send ") => {
                    let send_cmd = &input[5..];
                    let parts: Vec<&str> = send_cmd.splitn(2, ' ').collect();

                    if parts.len() == 2 {
                        let phone = parts[0];
                        let message = parts[1];

                        println!("📤 Queuing message '{}' to {}", message, phone);
                        println!("   (In a real implementation, this would send via the client)");

                        // In a real implementation:
                        // if let Err(e) = client.send_message(phone, message).await {
                        //     eprintln!("❌ Failed to send message: {}", e);
                        // } else {
                        //     println!("✅ Message sent successfully!");
                        // }
                    } else {
                        println!("❌ Usage: send <phone> <message>");
                        println!("   Example: send 1234567890 Hello from Rust!");
                    }
                }
                _ => {
                    println!("❓ Unknown command. Available commands:");
                    println!("   send <phone> <message> - Send a message");
                    println!("   status                 - Check connection status");
                    println!("   quit                   - Exit the program");
                }
            }
        }
    });

    println!("🎧 Starting event loop...");
    println!("📱 If not logged in, you'll see a QR code to scan with WhatsApp\n");

    // Main event loop
    let mut connected = false;
    while let Some(event) = event_stream.recv().await {
        match event {
            WhatsAppEvent::QRCode(code) => {
                println!("\n📱 QR CODE FOR WHATSAPP LOGIN");
                println!("================================");
                println!("{}", code);
                println!("================================");
                println!("📲 Scan this QR code with your WhatsApp mobile app");
                println!("   1. Open WhatsApp on your phone");
                println!("   2. Go to Settings > Linked Devices");
                println!("   3. Tap 'Link a Device'");
                println!("   4. Scan the QR code above\n");
            }

            WhatsAppEvent::MessageReceived(message) => {
                println!("\n📨 NEW MESSAGE");
                println!("From: {}", message.from);
                println!("Text: {}", message.text());
                println!(
                    "Time: {}",
                    chrono::DateTime::from_timestamp(message.timestamp, 0)
                        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                        .unwrap_or_else(|| message.timestamp.to_string())
                );
                println!("ID: {}\n", message.message_id);

                // Auto-reply example (be careful with this in production!)
                if message.text().to_lowercase().contains("ping") {
                    println!("🤖 Auto-replying with 'pong'...");
                    // In a real implementation:
                    // if let Err(e) = client.send_message(&message.from, "pong").await {
                    //     eprintln!("❌ Failed to send auto-reply: {}", e);
                    // }
                }
            }

            WhatsAppEvent::ConnectionStatusChanged { status, reason } => match status {
                ConnectionStatus::Connected => {
                    connected = true;
                    println!("\n🎉 SUCCESSFULLY CONNECTED TO WHATSAPP!");
                    println!("✅ You can now send and receive messages");
                    println!("💡 Try: send 1234567890 Hello from Rust!\n");
                }
                ConnectionStatus::Disconnected => {
                    connected = false;
                    println!("\n⚠️  DISCONNECTED FROM WHATSAPP");
                    if let Some(reason) = reason {
                        println!("Reason: {}", reason);
                    }
                    println!("🔄 Attempting to reconnect...\n");
                }
                ConnectionStatus::Connecting => {
                    println!("\n🔄 CONNECTING TO WHATSAPP...");
                    println!("⏳ Please wait...\n");
                }
                ConnectionStatus::LoggedOut => {
                    connected = false;
                    println!("\n🚪 LOGGED OUT FROM WHATSAPP");
                    if let Some(reason) = reason {
                        println!("Reason: {}", reason);
                    }
                    println!("📱 You'll need to scan the QR code again\n");
                }
            },

            WhatsAppEvent::Error { code, message } => {
                eprintln!("\n❌ WHATSAPP ERROR");
                eprintln!("Code: {}", code);
                eprintln!("Message: {}", message);

                match code {
                    1 => eprintln!("💡 This usually means the client handle is invalid"),
                    2 => eprintln!("💡 Make sure you're connected before sending messages"),
                    3 => eprintln!("💡 Check the phone number format (e.g., 1234567890)"),
                    4 => eprintln!("💡 Message sending failed - check your connection"),
                    5 => eprintln!("💡 Internal error - check the Go library logs"),
                    _ => eprintln!("💡 Unknown error code"),
                }
                eprintln!();
            }
        }
    }

    println!("🔚 Event stream ended. Cleaning up...");

    if connected {
        println!("📤 Disconnecting from WhatsApp...");
        if let Err(e) = client.disconnect().await {
            eprintln!("⚠️  Error during disconnect: {}", e);
        } else {
            println!("✅ Disconnected successfully");
        }
    }

    println!("👋 Program finished");
    Ok(())
}

// Helper function to demonstrate error handling patterns
async fn _demonstrate_error_handling(client: &WhatsAppClient) {
    println!("🧪 Demonstrating error handling patterns...\n");

    // Example 1: Invalid phone number
    match client.send_message("invalid-phone", "test").await {
        Ok(()) => println!("✅ Message sent (unexpected)"),
        Err(WhatsAppError::InvalidJid { jid, .. }) => {
            println!("❌ Invalid JID as expected: {}", jid);
        }
        Err(e) => println!("❌ Other error: {}", e),
    }

    // Example 2: Sending when not connected
    match client.send_message("1234567890", "test").await {
        Ok(()) => println!("✅ Message sent"),
        Err(WhatsAppError::NotConnected) => {
            println!("❌ Not connected as expected");
        }
        Err(e) => println!("❌ Other error: {}", e),
    }

    // Example 3: Check connection status
    match client.is_connected().await {
        Ok(true) => println!("✅ Client is connected"),
        Ok(false) => println!("ℹ️  Client is not connected"),
        Err(e) => println!("❌ Error checking status: {}", e),
    }

    println!();
}
