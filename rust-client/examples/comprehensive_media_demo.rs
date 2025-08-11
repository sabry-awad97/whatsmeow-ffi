use base64::Engine; // Import the trait for encode()
use colored::Colorize;
use tracing::Level;
use whatsapp_ffi_client::{
    core::entities::{LogLevel, MediaSource, MessageContent},
    ConnectionStatus, WhatsAppClientBuilder, WhatsAppEvent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🎬 WhatsApp FFI Comprehensive Media Demo");
    println!("{}", "═".repeat(80).bright_cyan().bold());
    println!("📱 Demonstrating ALL media message types:");
    println!("   🖼️  Images (PNG, JPEG, WebP, GIF)");
    println!("   🎥 Videos (MP4, AVI, MOV, MKV, WebM)");
    println!("   🎵 Audio & Voice Messages (MP3, AAC, OGG, Opus)");
    println!("   📄 Documents (PDF, DOC, TXT, ZIP, etc.)");
    println!("   😀 Stickers (WebP format)");
    println!("✨ Press Ctrl+C at any time for graceful shutdown");
    println!();

    // Create client with debug logging
    let mut client = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./comprehensive_media_demo.db")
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
                    display_comprehensive_message(&message);

                    // Demo comprehensive response logic
                    demo_comprehensive_responses(&message);
                }
                WhatsAppEvent::ConnectionStatusChanged { status, reason } => {
                    match status {
                        ConnectionStatus::Connected => {
                            println!();
                            println!("{}", "🎉".repeat(35).bright_green().bold());
                            println!(
                                "{}",
                                "    🎬 COMPREHENSIVE MEDIA DEMO READY! 🎬"
                                    .bright_white()
                                    .bold()
                            );
                            println!("{}", "🎉".repeat(35).bright_green().bold());
                            println!();

                            // Demo all media types
                            demo_all_media_types();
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
        "✨ Comprehensive Media Demo Authentication ✨"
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
        "   {} Send ANY media type to test comprehensive handling!",
        "3️⃣".bright_green()
    );
    println!();

    println!("{}", "📱 QR Code:".bright_cyan().bold());
    println!("{}", qr_data.bright_white());
    println!();
}

/// Display comprehensive message with all media type support
fn display_comprehensive_message(message: &whatsapp_ffi_client::core::entities::Message) {
    println!();
    println!("{}", "╔".repeat(80).bright_blue().bold());
    println!(
        "{}",
        "    📨 Comprehensive Message Analysis"
            .bright_white()
            .bold()
    );
    println!("{}", "╠".repeat(80).bright_cyan());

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

    // Comprehensive message type analysis
    match &message.message_type {
        whatsapp_ffi_client::core::entities::MessageType::Text { text } => {
            println!(
                "    {} {}",
                "💬 Type:".bright_yellow().bold(),
                "Text Message".bright_green().bold()
            );
            println!(
                "    {} {}",
                "📝 Content:".bright_yellow().bold(),
                text.bright_white()
            );
        }
        whatsapp_ffi_client::core::entities::MessageType::Image {
            caption,
            media_info,
        } => {
            println!(
                "    {} {}",
                "🖼️  Type:".bright_yellow().bold(),
                "Image Message".bright_magenta().bold()
            );
            display_media_info(media_info);
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Video {
            caption,
            media_info,
        } => {
            println!(
                "    {} {}",
                "🎥 Type:".bright_yellow().bold(),
                "Video Message".bright_magenta().bold()
            );
            display_media_info(media_info);
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Audio {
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
            display_media_info(media_info);
        }
        whatsapp_ffi_client::core::entities::MessageType::Document {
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
            display_media_info(media_info);
            if let Some(caption) = caption {
                println!(
                    "    {} {}",
                    "📝 Caption:".bright_yellow().bold(),
                    caption.bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Sticker { media_info } => {
            println!(
                "    {} {}",
                "😀 Type:".bright_yellow().bold(),
                "Sticker Message".bright_magenta().bold()
            );
            display_media_info(media_info);
        }
    }

    println!("{}", "╚".repeat(80).bright_blue().bold());
    println!();
}

/// Display media information
fn display_media_info(media_info: &whatsapp_ffi_client::core::entities::MediaInfo) {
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
    if let Some(duration) = media_info.duration {
        println!(
            "    {} {}s",
            "⏱️  Duration:".bright_yellow().bold(),
            duration.to_string().bright_white()
        );
    }
}

/// Demo all media types with sample data
fn demo_all_media_types() {
    println!(
        "{}",
        "🎬 Comprehensive Media Types Showcase"
            .bright_magenta()
            .bold()
    );
    println!("{}", "─".repeat(80).bright_cyan());

    // Sample PNG data for demonstration
    let sample_png_data = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
        0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR chunk
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1 pixel
        0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53, // RGB, no compression
        0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, // IDAT chunk
        0x54, 0x08, 0x99, 0x01, 0x01, 0x00, 0x00, 0xFF, // Minimal image data
        0xFF, 0x00, 0x00, 0x00, 0x02, 0x00, 0x01, 0xE2, 0x21, 0xBC, 0x33, 0x00, 0x00, 0x00, 0x00,
        0x49, // IEND chunk
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    // Demo Image Message
    println!("{}", "🖼️  Image Message Demo:".bright_green().bold());
    let image_source = MediaSource::Base64 {
        data: base64::engine::general_purpose::STANDARD.encode(&sample_png_data),
    };
    let image_message = MessageContent::Image {
        source: image_source,
        caption: Some("Sample PNG image with comprehensive metadata".to_string()),
        quoted_message_id: None,
        mime_type: Some("image/png".to_string()),
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "image/png".bright_white()
    );
    println!(
        "   {} {}",
        "📝 Caption:".bright_green(),
        "Sample PNG image with comprehensive metadata".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        image_message.to_json().len().to_string().bright_cyan()
    );
    println!();
    println!();

    // Demo Video Message
    println!("{}", "🎥 Video Message Demo:".bright_green().bold());
    let video_message = MessageContent::Video {
        source: MediaSource::LocalPath {
            path: "/path/to/video.mp4".to_string(),
        },
        caption: Some("Sample video with duration and quality info".to_string()),
        quoted_message_id: None,
        mime_type: Some("video/mp4".to_string()),
        duration: Some(120), // 2 minutes
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "video/mp4".bright_white()
    );
    println!(
        "   {} {}",
        "⏱️  Duration:".bright_magenta(),
        "120 seconds".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        video_message.to_json().len().to_string().bright_cyan()
    );
    println!();

    // Demo Audio Message
    println!("{}", "🎵 Audio Message Demo:".bright_green().bold());
    let audio_message = MessageContent::Audio {
        source: MediaSource::LocalPath {
            path: "/path/to/music.mp3".to_string(),
        },
        quoted_message_id: None,
        mime_type: Some("audio/mpeg".to_string()),
        duration: Some(180), // 3 minutes
        is_voice: false,
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "audio/mpeg".bright_white()
    );
    println!(
        "   {} {}",
        "⏱️  Duration:".bright_magenta(),
        "180 seconds".bright_white()
    );
    println!(
        "   {} {}",
        "🎵 Type:".bright_blue(),
        "Music (not voice)".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        audio_message.to_json().len().to_string().bright_cyan()
    );
    println!();

    // Demo Voice Message
    println!("{}", "🎤 Voice Message Demo:".bright_green().bold());
    let voice_message = MessageContent::Audio {
        source: MediaSource::Base64 {
            data: "base64_voice_data".to_string(),
        },
        quoted_message_id: None,
        mime_type: Some("audio/ogg; codecs=opus".to_string()),
        duration: Some(15), // 15 seconds
        is_voice: true,
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "audio/ogg; codecs=opus".bright_white()
    );
    println!(
        "   {} {}",
        "⏱️  Duration:".bright_magenta(),
        "15 seconds".bright_white()
    );
    println!(
        "   {} {}",
        "🎤 Type:".bright_blue(),
        "Voice message".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        voice_message.to_json().len().to_string().bright_cyan()
    );
    println!();

    // Demo Document Message
    println!("{}", "📄 Document Message Demo:".bright_green().bold());
    let document_message = MessageContent::Document {
        source: MediaSource::LocalPath {
            path: "/path/to/document.pdf".to_string(),
        },
        caption: Some("Important PDF document".to_string()),
        quoted_message_id: None,
        mime_type: Some("application/pdf".to_string()),
        filename: Some("important_document.pdf".to_string()),
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "application/pdf".bright_white()
    );
    println!(
        "   {} {}",
        "📁 Filename:".bright_green(),
        "important_document.pdf".bright_white()
    );
    println!(
        "   {} {}",
        "📝 Caption:".bright_blue(),
        "Important PDF document".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        document_message.to_json().len().to_string().bright_cyan()
    );
    println!();

    // Demo Sticker Message
    println!("{}", "😀 Sticker Message Demo:".bright_green().bold());
    let sticker_message = MessageContent::Sticker {
        source: MediaSource::LocalPath {
            path: "/path/to/sticker.webp".to_string(),
        },
        mime_type: Some("image/webp".to_string()),
    };
    println!(
        "   {} {}",
        "📄 MIME:".bright_cyan(),
        "image/webp".bright_white()
    );
    println!(
        "   {} {}",
        "😀 Format:".bright_blue(),
        "WebP sticker format".bright_white()
    );
    println!(
        "   {} {} chars",
        "📊 JSON:".bright_yellow(),
        sticker_message.to_json().len().to_string().bright_cyan()
    );
    println!();

    println!(
        "{}",
        "✅ All media types ready for comprehensive messaging!"
            .bright_green()
            .bold()
    );
    println!("{}", "─".repeat(80).bright_cyan());
    println!();
}

/// Demo comprehensive response logic for all message types
fn demo_comprehensive_responses(message: &whatsapp_ffi_client::core::entities::Message) {
    println!(
        "{}",
        "🤖 Comprehensive Response Logic:".bright_blue().bold()
    );

    match &message.message_type {
        whatsapp_ffi_client::core::entities::MessageType::Text { text } => {
            let text_lower = text.to_lowercase();
            if text_lower.contains("hello") || text_lower.contains("hi") {
                println!(
                    "   {} Would send: Comprehensive greeting with media showcase!",
                    "💬".bright_green()
                );
            } else if text_lower.contains("media") || text_lower.contains("demo") {
                println!(
                    "   {} Would send: Full media capabilities demonstration!",
                    "🎬".bright_green()
                );
            } else {
                println!(
                    "   {} Would send: Enhanced echo with media options",
                    "🔄".bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Image { .. } => {
            println!(
                "   {} Would send: Image analysis complete! Detected format and metadata.",
                "🖼️".bright_green()
            );
        }
        whatsapp_ffi_client::core::entities::MessageType::Video { .. } => {
            println!(
                "   {} Would send: Video processed! Duration and quality analyzed.",
                "🎥".bright_green()
            );
        }
        whatsapp_ffi_client::core::entities::MessageType::Audio { is_voice, .. } => {
            if *is_voice {
                println!(
                    "   {} Would send: Voice message transcribed and processed!",
                    "🎤".bright_green()
                );
            } else {
                println!(
                    "   {} Would send: Audio file analyzed! Music metadata extracted.",
                    "🎵".bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Document { filename, .. } => {
            if let Some(filename) = filename {
                println!(
                    "   {} Would send: Document '{}' processed successfully!",
                    "📄".bright_green(),
                    filename.bright_white()
                );
            } else {
                println!(
                    "   {} Would send: Document received and analyzed!",
                    "📄".bright_green()
                );
            }
        }
        whatsapp_ffi_client::core::entities::MessageType::Sticker { .. } => {
            println!(
                "   {} Would send: Cool sticker! Here's a response sticker! 😄",
                "😀".bright_green()
            );
        }
    }

    println!();
}
