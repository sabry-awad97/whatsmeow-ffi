use colored::Colorize;
use tracing::Level;
use whatsapp_ffi_client::{
    core::entities::{LogLevel, MessageType},
    ConnectionStatus, WhatsAppClientBuilder, WhatsAppEvent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🎨 WhatsApp FFI Media Messages Demo");
    println!("{}", "═".repeat(70).bright_cyan().bold());
    println!("📱 Demonstrating enhanced message capabilities");
    println!("✨ Press Ctrl+C at any time for graceful shutdown");
    println!();

    // Create client with debug logging to see media processing
    let mut client = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./media_demo.db")
        .with_log_level(LogLevel::Debug)
        .build()?;

    // Connect to WhatsApp
    client.connect().await?;

    // Run event loop with enhanced message handling
    client
        .run_event_loop(|event| {
            match event {
                WhatsAppEvent::QRCode(code) => {
                    display_qr_code(&code);
                }
                WhatsAppEvent::MessageReceived(message) => {
                    display_enhanced_message(&message);

                    // Demo: Show what type of response we would send
                    demo_response_logic(&message);
                }
                WhatsAppEvent::ConnectionStatusChanged { status, reason } => match status {
                    ConnectionStatus::Connected => {
                        println!();
                        println!("{}", "🌟".repeat(25).bright_yellow().bold());
                        println!(
                            "{}",
                            "    🎉 CONNECTED - MEDIA DEMO READY! 🎉"
                                .bright_green()
                                .bold()
                        );
                        println!("{}", "🌟".repeat(25).bright_yellow().bold());
                        println!();
                        println!(
                            "{}",
                            "📱 Send messages to see enhanced media handling!".bright_cyan()
                        );
                        println!(
                            "{}",
                            "🖼️  Images, videos, documents will be parsed and displayed"
                                .bright_green()
                        );
                        println!(
                            "{}",
                            "🎵 Audio and voice messages are fully supported".bright_magenta()
                        );
                        println!("{}", "═".repeat(70).bright_blue().bold());
                        println!();
                    }
                    ConnectionStatus::Disconnected => {
                        println!("{}", "❌ Disconnected from WhatsApp".bright_red());
                        if let Some(reason) = reason {
                            println!("{} {}", "📝 Reason:".bright_yellow(), reason.bright_white());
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
                        if let Some(reason) = reason {
                            println!("{} {}", "📝 Reason:".bright_cyan(), reason.bright_white());
                        }
                    }
                },
                WhatsAppEvent::Error { code, message } => {
                    println!();
                    println!("{}", "🚨 ERROR DETECTED".bright_red().bold());
                    println!("{}", "═".repeat(50).bright_red());
                    println!(
                        "{} {}",
                        "🔢 Error Code:".bright_yellow().bold(),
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

/// Display QR code with beautiful formatting
fn display_qr_code(qr_data: &str) {
    println!();
    println!(
        "{}",
        "✨ WhatsApp Media Demo Authentication ✨"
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
        "   {} Send images, videos, or documents to test!",
        "3️⃣".bright_green()
    );
    println!();

    // Simple QR code display (you can enhance this with the beautiful version)
    println!("{}", "📱 QR Code:".bright_cyan().bold());
    println!("{}", qr_data.bright_white());
    println!();
}

/// Display enhanced message with media type detection
fn display_enhanced_message(message: &whatsapp_ffi_client::core::entities::Message) {
    println!();
    println!("{}", "╔".repeat(80).bright_cyan().bold());
    println!(
        "{}",
        "    📨 Enhanced Message Received".bright_white().bold()
    );
    println!("{}", "╠".repeat(80).bright_blue());

    println!(
        "    {} {}",
        "👤 From:".bright_yellow().bold(),
        message.from.bright_white()
    );
    println!(
        "    {} {}",
        "🆔 ID:".bright_yellow().bold(),
        message.message_id.bright_cyan()
    );

    // Display message content based on type
    match &message.message_type {
        MessageType::Text { text } => {
            println!(
                "    {} {}",
                "💬 Text:".bright_yellow().bold(),
                text.bright_green()
            );
        }
        MessageType::Image {
            caption,
            media_info,
        } => {
            println!(
                "    {} {}",
                "🖼️  Type:".bright_yellow().bold(),
                "Image Message".bright_magenta().bold()
            );
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
            if let Some(size) = media_info.file_size {
                println!(
                    "    {} {}",
                    "📏 Size:".bright_yellow().bold(),
                    format!("{} bytes", size).bright_white()
                );
            }
            if let Some(width) = media_info.width {
                if let Some(height) = media_info.height {
                    println!(
                        "    {} {}x{}",
                        "📐 Dimensions:".bright_yellow().bold(),
                        width.to_string().bright_white(),
                        height.to_string().bright_white()
                    );
                }
            }
        }
        MessageType::Video {
            caption,
            media_info,
        } => {
            println!(
                "    {} {}",
                "🎥 Type:".bright_yellow().bold(),
                "Video Message".bright_magenta().bold()
            );
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
            if let Some(duration) = media_info.duration {
                println!(
                    "    {} {}s",
                    "⏱️  Duration:".bright_yellow().bold(),
                    duration.to_string().bright_white()
                );
            }
        }
        MessageType::Audio {
            media_info,
            is_voice,
        } => {
            let audio_type = if *is_voice {
                "🎤 Voice Message"
            } else {
                "🎵 Audio Message"
            };
            println!(
                "    {} {}",
                "🔊 Type:".bright_yellow().bold(),
                audio_type.bright_magenta().bold()
            );
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
            if let Some(duration) = media_info.duration {
                println!(
                    "    {} {}s",
                    "⏱️  Duration:".bright_yellow().bold(),
                    duration.to_string().bright_white()
                );
            }
        }
        MessageType::Document {
            caption,
            media_info,
            filename,
        } => {
            println!(
                "    {} {}",
                "📄 Type:".bright_yellow().bold(),
                "Document Message".bright_magenta().bold()
            );
            if let Some(filename) = filename {
                println!(
                    "    {} {}",
                    "📁 File:".bright_yellow().bold(),
                    filename.bright_green()
                );
            }
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
        }
        MessageType::Sticker { media_info } => {
            println!(
                "    {} {}",
                "😀 Type:".bright_yellow().bold(),
                "Sticker Message".bright_magenta().bold()
            );
            println!(
                "    {} {}",
                "📄 MIME:".bright_yellow().bold(),
                media_info.mime_type.bright_cyan()
            );
        }
    }

    println!("{}", "╚".repeat(80).bright_cyan().bold());
    println!();
}

/// Demo logic for different response types
fn demo_response_logic(message: &whatsapp_ffi_client::core::entities::Message) {
    match &message.message_type {
        MessageType::Text { text } => {
            if text.to_lowercase().contains("hello") {
                println!(
                    "{}",
                    "🤖 Would respond: Hello! Send me an image to test media handling!"
                        .bright_blue()
                );
            }
        }
        MessageType::Image { .. } => {
            println!(
                "{}",
                "🤖 Would respond: Beautiful image! I can see all the metadata.".bright_blue()
            );
        }
        MessageType::Video { .. } => {
            println!(
                "{}",
                "🤖 Would respond: Great video! Duration and quality detected.".bright_blue()
            );
        }
        MessageType::Audio { is_voice, .. } => {
            if *is_voice {
                println!(
                    "{}",
                    "🤖 Would respond: Voice message received and processed!".bright_blue()
                );
            } else {
                println!(
                    "{}",
                    "🤖 Would respond: Audio file received with full metadata!".bright_blue()
                );
            }
        }
        MessageType::Document { .. } => {
            println!(
                "{}",
                "🤖 Would respond: Document received! I can process various file types."
                    .bright_blue()
            );
        }
        MessageType::Sticker { .. } => {
            println!("{}", "🤖 Would respond: Nice sticker! 😄".bright_blue());
        }
    }
}
