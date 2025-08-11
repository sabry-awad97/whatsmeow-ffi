use colored::Colorize;
use tracing::Level;
use whatsapp_ffi_client::{
    core::entities::{ImageSource, LogLevel, MessageContent},
    ConnectionStatus, WhatsAppClientBuilder, WhatsAppEvent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🚀 WhatsApp FFI Enhanced Message Sending Demo");
    println!("{}", "═".repeat(80).bright_cyan().bold());
    println!("📱 Demonstrating enhanced message sending with MIME type support");
    println!("✨ Press Ctrl+C at any time for graceful shutdown");
    println!();

    // Create client with debug logging
    let mut client = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./enhanced_sending_demo.db")
        .with_log_level(LogLevel::Debug)
        .build()?;

    // Connect to WhatsApp
    client.connect().await?;

    // Run event loop
    client
        .run_event_loop(|event| {
            match event {
                WhatsAppEvent::QRCode(code) => {
                    display_qr_code(&code);
                }
                WhatsAppEvent::MessageReceived(message) => {
                    display_message(&message);

                    // Demo: Respond with different message types based on received content
                    demo_enhanced_responses(&message);
                }
                WhatsAppEvent::ConnectionStatusChanged { status, reason } => {
                    match status {
                        ConnectionStatus::Connected => {
                            println!();
                            println!("{}", "🎉".repeat(30).bright_green().bold());
                            println!(
                                "{}",
                                "    ✨ ENHANCED SENDING DEMO READY! ✨"
                                    .bright_white()
                                    .bold()
                            );
                            println!("{}", "🎉".repeat(30).bright_green().bold());
                            println!();

                            // Demo different message types
                            demo_message_types();
                        }
                        ConnectionStatus::Disconnected => {
                            println!("{}", "❌ Disconnected from WhatsApp".bright_red());
                            if let Some(reason) = reason {
                                println!(
                                    "{} {}",
                                    "📝 Reason:".bright_yellow(),
                                    reason.bright_white()
                                );
                            }
                        }
                        ConnectionStatus::Connecting => {
                            println!(
                                "{}",
                                "🔄 Connecting to WhatsApp servers...".bright_blue().bold()
                            );
                        }
                        ConnectionStatus::LoggedOut => {
                            println!("{}", "🚪 Logged out from WhatsApp".bright_yellow());
                        }
                    }
                }
                WhatsAppEvent::Error { code, message } => {
                    println!();
                    println!("{}", "🚨 ERROR DETECTED".bright_red().bold());
                    println!("{}", "═".repeat(50).bright_red());
                    println!(
                        "{} {}",
                        "🔢 Code:".bright_yellow().bold(),
                        code.to_string().bright_white()
                    );
                    println!(
                        "{} {}",
                        "💬 Message:".bright_yellow().bold(),
                        message.bright_red()
                    );
                    println!("{}", "═".repeat(50).bright_red());
                    println!();
                }
            }
        })
        .await?;

    Ok(())
}

/// Display QR code for authentication
fn display_qr_code(qr_data: &str) {
    println!();
    println!(
        "{}",
        "✨ Enhanced Sending Demo Authentication ✨"
            .bright_cyan()
            .bold()
    );
    println!();
    println!("{}", "📋 Setup Instructions:".bright_yellow().bold());
    println!(
        "   {} Open WhatsApp → Settings → Linked Devices",
        "1️⃣".bright_green()
    );
    println!(
        "   {} Tap 'Link a Device' and scan the QR code",
        "2️⃣".bright_green()
    );
    println!(
        "   {} Send messages to test enhanced responses!",
        "3️⃣".bright_green()
    );
    println!();

    println!("{}", "📱 QR Code:".bright_cyan().bold());
    println!("{}", qr_data.bright_white());
    println!();
}

/// Display received message with enhanced formatting
fn display_message(message: &whatsapp_ffi_client::core::entities::Message) {
    println!();
    println!("{}", "╔".repeat(70).bright_blue().bold());
    println!("{}", "    📨 Message Received".bright_white().bold());
    println!("{}", "╠".repeat(70).bright_cyan());

    println!(
        "    {} {}",
        "👤 From:".bright_yellow().bold(),
        message.from.bright_white()
    );
    println!(
        "    {} {}",
        "💬 Content:".bright_yellow().bold(),
        message.text().bright_green()
    );

    if message.is_media() {
        println!(
            "    {} {}",
            "🎨 Type:".bright_yellow().bold(),
            "Media Message".bright_magenta().bold()
        );
        if let Some(media_info) = message.media_info() {
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
        }
    }

    println!("{}", "╚".repeat(70).bright_blue().bold());
    println!();
}

/// Demo different enhanced message types
fn demo_message_types() {
    println!(
        "{}",
        "🎨 Enhanced Message Types Demo".bright_magenta().bold()
    );
    println!("{}", "─".repeat(50).bright_cyan());

    // Text message with mentions
    println!("{}", "📝 Text Message with Mentions:".bright_green().bold());
    let text_with_mentions = MessageContent::Text {
        text: "Hello @1234567890! This is a mention test.".to_string(),
        quoted_message_id: None,
        mentioned_numbers: Some(vec!["1234567890".to_string()]),
    };
    println!("   JSON: {}", text_with_mentions.to_json().bright_cyan());
    println!();

    // Image message from base64
    println!("{}", "🖼️  Image Message (Base64):".bright_green().bold());
    let sample_png_data = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
        0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR chunk
    ];

    if let Ok(image_source) = ImageSource::from_bytes(&sample_png_data) {
        let image_message = MessageContent::Image {
            source: image_source,
            caption: Some("Sample PNG image with auto-detected MIME type".to_string()),
            quoted_message_id: None,
            mime_type: Some("image/png".to_string()),
        };
        println!("   MIME Type: {}", "image/png".bright_magenta());
        println!(
            "   Caption: {}",
            "Sample PNG image with auto-detected MIME type".bright_green()
        );
        println!(
            "   JSON Length: {} characters",
            image_message.to_json().len().to_string().bright_cyan()
        );
    }
    println!();

    println!(
        "{}",
        "✅ All message types ready for sending!"
            .bright_green()
            .bold()
    );
    println!("{}", "─".repeat(50).bright_cyan());
    println!();
}

/// Demo enhanced response logic
fn demo_enhanced_responses(message: &whatsapp_ffi_client::core::entities::Message) {
    let text = message.text().to_lowercase();

    println!("{}", "🤖 Enhanced Response Logic:".bright_blue().bold());

    if text.contains("hello") || text.contains("hi") {
        println!(
            "   {} Would send: Enhanced greeting with mentions!",
            "💬".bright_green()
        );
        let response = MessageContent::Text {
            text: format!(
                "Hello {}! 👋 Welcome to the enhanced messaging demo!",
                message.from
            ),
            quoted_message_id: Some(message.message_id.clone()),
            mentioned_numbers: None,
        };
        println!(
            "   {} JSON: {}",
            "📤".bright_cyan(),
            response.to_json().bright_white()
        );
    } else if text.contains("image") || text.contains("picture") {
        println!(
            "   {} Would send: Sample image with caption!",
            "🖼️".bright_green()
        );
        println!("   {} MIME Type: image/png", "📄".bright_cyan());
        println!(
            "   {} Caption: Here's a sample image for you!",
            "📝".bright_green()
        );
    } else if text.contains("test") {
        println!(
            "   {} Would send: Test response with enhanced features!",
            "🧪".bright_green()
        );
        let response = MessageContent::Text {
            text: "This is a test response with enhanced messaging capabilities! 🚀".to_string(),
            quoted_message_id: Some(message.message_id.clone()),
            mentioned_numbers: Some(vec![message.from.replace("@s.whatsapp.net", "")]),
        };
        println!(
            "   {} JSON: {}",
            "📤".bright_cyan(),
            response.to_json().bright_white()
        );
    } else {
        println!(
            "   {} Would send: Enhanced echo response",
            "🔄".bright_green()
        );
        println!(
            "   {} Original: {}",
            "📥".bright_yellow(),
            message.text().bright_white()
        );
    }

    println!();
}
