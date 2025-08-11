use chrono::Utc;
use colored::*;
use qrcode::render::unicode;
use qrcode::QrCode;
use tracing::Level;

use whatsapp_ffi_client::{ConnectionStatus, WhatsAppClient, WhatsAppEvent};

/// Renders a stunning QR code in the terminal with beautiful styling
pub fn render_qr_code(qr_data: &str) {
    match QrCode::new(qr_data.as_bytes()) {
        Ok(code) => {
            // Render the QR code with high-density Unicode characters for better clarity
            let image = code
                .render::<unicode::Dense1x2>()
                .dark_color(unicode::Dense1x2::Light)
                .light_color(unicode::Dense1x2::Dark)
                .quiet_zone(false) // Remove quiet zone for more compact display
                .build();

            let lines: Vec<&str> = image.lines().collect();
            let width = lines[0].chars().count();

            // Create a beautiful header with gradient-like effect
            println!();
            println!(
                "    {}",
                "✨ WhatsApp Authentication QR Code ✨".bright_cyan().bold()
            );
            println!();

            // Create decorative top border with double lines
            print!("    {}", "╔".bright_magenta().bold());
            for i in 0..width + 4 {
                if i % 4 == 0 {
                    print!("{}", "═".bright_cyan().bold());
                } else {
                    print!("{}", "═".bright_blue());
                }
            }
            println!("{}", "╗".bright_magenta().bold());

            // Add padding line with side decorations
            println!(
                "    {}{}{}",
                "║".bright_magenta().bold(),
                " ".repeat(width + 4),
                "║".bright_magenta().bold()
            );

            // Print QR code with beautiful side borders and padding
            for (i, line) in lines.iter().enumerate() {
                let left_border = if i % 3 == 0 {
                    "║".bright_magenta().bold()
                } else {
                    "║".bright_blue()
                };
                let right_border = if i % 3 == 0 {
                    "║".bright_magenta().bold()
                } else {
                    "║".bright_blue()
                };

                println!("    {}  {}  {}", left_border, line, right_border);
            }

            // Add padding line
            println!(
                "    {}{}{}",
                "║".bright_magenta().bold(),
                " ".repeat(width + 4),
                "║".bright_magenta().bold()
            );

            // Create decorative bottom border
            print!("    {}", "╚".bright_magenta().bold());
            for i in 0..width + 4 {
                if i % 4 == 0 {
                    print!("{}", "═".bright_cyan().bold());
                } else {
                    print!("{}", "═".bright_blue());
                }
            }
            println!("{}", "╝".bright_magenta().bold());

            // Add beautiful footer with instructions
            println!();
            println!(
                "    {}",
                "📱 Open WhatsApp → Settings → Linked Devices → Link a Device".bright_yellow()
            );
            println!(
                "    {}",
                "⚡ Scan the QR code above to connect instantly!"
                    .bright_green()
                    .bold()
            );
            println!();
        }
        Err(e) => {
            println!(
                "    {}",
                "❌ Failed to generate QR code".bright_red().bold()
            );
            println!("    {}", format!("Error: {}", e).bright_red());
            println!("    {}", "📝 Raw QR data:".bright_yellow());
            println!("    {}", qr_data.bright_white());
        }
    }
}

/// Displays a beautifully formatted QR code with enhanced styling
fn display_qr_code(qr_data: &str) {
    // Create a stunning header with animated-like border
    println!();
    println!("{}", "╔".repeat(80).bright_magenta().bold());
    println!(
        "{}",
        "    � WhatsApp FFI Authentication Portal 🚀"
            .bright_cyan()
            .bold()
    );
    println!("{}", "╚".repeat(80).bright_magenta().bold());
    println!();

    // Display step-by-step instructions with beautiful formatting
    println!("{}", "📋 Quick Setup Guide:".bright_yellow().bold());
    println!(
        "   {} Open WhatsApp on your mobile device",
        "1️⃣".bright_green()
    );
    println!(
        "   {} Navigate to Settings → Linked Devices",
        "2️⃣".bright_green()
    );
    println!("   {} Tap 'Link a Device' button", "3️⃣".bright_green());
    println!(
        "   {} Scan the beautiful QR code below",
        "4️⃣".bright_green()
    );
    println!();

    // Render the beautiful QR code
    render_qr_code(qr_data);

    // Add a beautiful waiting message with animation-like effect
    println!(
        "{}",
        "⏳ Waiting for authentication...".bright_yellow().bold()
    );
    println!(
        "{}",
        "✨ Your connection will be established automatically once scanned!".bright_green()
    );
    println!();
    println!("{}", "═".repeat(80).bright_blue());
    println!();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🚀 Starting Beautiful WhatsApp FFI Client");
    println!("📝 Press Ctrl+C at any time for graceful shutdown");
    println!("✨ Built-in signal handling will disconnect cleanly");
    println!();

    // Determine library path based on platform
    let library_path = if cfg!(target_os = "windows") {
        "../go-lib/whatsapp_ffi.dll"
    } else if cfg!(target_os = "macos") {
        "../go-lib/libwhatsapp_ffi.dylib"
    } else {
        "../go-lib/libwhatsapp_ffi.so"
    };

    // Create WhatsApp client
    let mut client = WhatsAppClient::new(library_path, "./whatsapp.db")?;

    // Connect to WhatsApp
    client.connect().await?;

    // Run event loop with custom handler
    client
        .run_event_loop(|event| {
            match event {
                WhatsAppEvent::QRCode(code) => {
                    display_qr_code(&code);
                }
                WhatsAppEvent::MessageReceived(message) => {
                    // Beautiful message display with gradient-like borders
                    println!();
                    println!("{}", "╔".repeat(70).bright_cyan().bold());
                    println!(
                        "{}",
                        "    📨 Incoming WhatsApp Message".bright_white().bold()
                    );
                    println!("{}", "╠".repeat(70).bright_blue());
                    println!(
                        "    {} {}",
                        "👤 Sender:".bright_yellow().bold(),
                        message.from.bright_white()
                    );
                    println!(
                        "    {} {}",
                        "💬 Message:".bright_yellow().bold(),
                        message.text().bright_green()
                    );
                    println!(
                        "    {} {}",
                        "🕐 Received:".bright_yellow().bold(),
                        Utc::now().format("%H:%M:%S").to_string().bright_cyan()
                    );
                    println!("{}", "╚".repeat(70).bright_cyan().bold());
                    println!();

                    // Echo the message back (be careful with this in production!)
                    // tokio::spawn(async move {
                    //     if let Err(e) = client.send_message(&message.from, &format!("Echo: {}", message.text)).await {
                    //         eprintln!("Failed to send echo: {}", e);
                    //     }
                    // });
                }
                WhatsAppEvent::ConnectionStatusChanged { status, reason } => {
                    match status {
                        ConnectionStatus::Connected => {
                            // Spectacular connection success display
                            println!();
                            println!("{}", "🌟".repeat(25).bright_yellow().bold());
                            println!(
                                "{}",
                                "    🎉 CONNECTION ESTABLISHED! 🎉".bright_green().bold()
                            );
                            println!("{}", "🌟".repeat(25).bright_yellow().bold());
                            println!();
                            println!(
                                "{}",
                                "✨ Your WhatsApp device is now successfully linked!"
                                    .bright_cyan()
                                    .bold()
                            );
                            println!(
                                "{}",
                                "� Ready to send and receive messages instantly!".bright_green()
                            );
                            println!(
                                "{}",
                                "💫 Enjoy seamless messaging through the FFI bridge!"
                                    .bright_magenta()
                            );
                            println!();
                            println!("{}", "═".repeat(80).bright_blue().bold());
                            println!();

                            // Example: Send a message once connected
                            // tokio::spawn(async move {
                            //     tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                            //     if let Err(e) = client.send_message("1234567890", "Hello from Rust!").await {
                            //         eprintln!("Failed to send message: {}", e);
                            //     }
                            // });
                        }
                        ConnectionStatus::Disconnected => {
                            println!();
                            println!("{}", "⚠️  CONNECTION LOST".bright_red().bold());
                            println!("{}", "─".repeat(50).bright_red());
                            if let Some(reason) = reason {
                                println!(
                                    "{} {}",
                                    "📝 Reason:".bright_yellow(),
                                    reason.bright_white()
                                );
                            }
                            println!(
                                "{}",
                                "🔄 Attempting automatic reconnection...".bright_cyan()
                            );
                            println!(
                                "{}",
                                "⏳ Please wait while we restore your connection".bright_blue()
                            );
                            println!();
                        }
                        ConnectionStatus::Connecting => {
                            println!(
                                "{}",
                                "🔄 Establishing connection to WhatsApp servers..."
                                    .bright_blue()
                                    .bold()
                            );
                            println!(
                                "{}",
                                "⏳ Initializing secure communication channel...".bright_cyan()
                            );
                            println!("{}", "✨ Almost ready!".bright_green());
                        }
                        ConnectionStatus::LoggedOut => {
                            println!();
                            println!("{}", "🚪 SESSION ENDED".bright_yellow().bold());
                            println!("{}", "─".repeat(40).bright_yellow());
                            if let Some(reason) = reason {
                                println!(
                                    "{} {}",
                                    "📝 Logout reason:".bright_cyan(),
                                    reason.bright_white()
                                );
                            }
                            println!(
                                "{}",
                                "📱 Please scan a new QR code to reconnect".bright_green()
                            );
                            println!("{}", "🔄 Waiting for new authentication...".bright_blue());
                            println!();
                        }
                    }
                }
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
