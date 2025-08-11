use tracing::Level;
use whatsapp_ffi_client::WhatsAppClientBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🚀 Starting WhatsApp FFI Client with built-in Ctrl+C handling");
    println!("📝 Press Ctrl+C at any time for graceful shutdown");
    println!();

    // Create client with correct paths for current directory
    let mut client = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./whatsapp.db")
        .build()?;

    // Connect to WhatsApp
    client.connect().await?;

    // Run with default logging and built-in Ctrl+C handling
    // This will automatically handle QR codes, messages, and connection status
    client.run_with_default_logging().await?;

    println!("👋 Application ended gracefully");
    Ok(())
}
