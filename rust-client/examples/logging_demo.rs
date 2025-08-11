use tracing::Level;
use whatsapp_ffi_client::WhatsAppClientBuilder;
use whatsapp_ffi_client::core::entities::LogLevel;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Rust-side logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    println!("🔧 WhatsApp FFI Logging Interface Demo");
    println!("{}", "═".repeat(60));
    println!();

    // Create client with different logging configurations
    println!("📋 Testing different logging configurations:");
    println!();

    // Test 1: Default logging (INFO level)
    println!("1️⃣ Creating client with default logging (INFO level)");
    let client1 = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./test1.db")
        .build()?;

    println!(
        "   Current global log level: {:?}",
        client1.get_global_log_level()?
    );
    println!(
        "   Current client log level: {:?}",
        client1.get_log_level()?
    );
    println!();

    // Test 2: Client with suppressed logging
    println!("2️⃣ Creating client with suppressed Go logging");
    let client2 = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./test2.db")
        .suppress_go_logs()
        .build()?;

    println!("   Client 2 log level: {:?}", client2.get_log_level()?);
    println!();

    // Test 3: Client with DEBUG logging
    println!("3️⃣ Creating client with DEBUG logging");
    let client3 = WhatsAppClientBuilder::new()
        .library_path("../go-lib/whatsapp_ffi.dll")
        .db_path("./test3.db")
        .with_log_level(LogLevel::Debug)
        .build()?;

    println!("   Client 3 log level: {:?}", client3.get_log_level()?);
    println!();

    // Test 4: Dynamic log level changes
    println!("4️⃣ Testing dynamic log level changes");
    println!("   Setting global log level to ERROR...");
    client1.set_global_log_level(LogLevel::Error)?;
    println!(
        "   New global log level: {:?}",
        client1.get_global_log_level()?
    );

    println!("   Setting client1 to WARN level...");
    client1.set_log_level(LogLevel::Warn)?;
    println!("   Client1 log level: {:?}", client1.get_log_level()?);
    println!();

    // Test 5: Demonstrate different log levels
    println!("5️⃣ Testing different log levels with actual operations");
    println!("   Setting client1 to DEBUG for verbose output...");
    client1.set_log_level(LogLevel::Debug)?;

    println!("   Attempting to connect (this will show debug logs)...");
    if let Err(e) = client1.connect().await {
        println!("   Connection failed (expected): {}", e);
    }
    println!();

    println!("   Setting client1 to OFF to suppress all logs...");
    client1.suppress_go_logs()?;
    println!("   Client1 log level: {:?}", client1.get_log_level()?);

    println!("   Attempting another operation (no Go logs should appear)...");
    if let Err(e) = client1.connect().await {
        println!("   Connection failed (expected, but no Go logs): {}", e);
    }
    println!();

    // Test 6: Show log level control per client
    println!("6️⃣ Demonstrating per-client log level control");
    println!("   Client1 level: {:?}", client1.get_log_level()?);
    println!("   Client2 level: {:?}", client2.get_log_level()?);
    println!("   Client3 level: {:?}", client3.get_log_level()?);
    println!("   Global level: {:?}", client1.get_global_log_level()?);
    println!();

    println!("✅ Logging interface demo completed successfully!");
    println!("{}", "═".repeat(60));
    println!();
    println!("Key Features Demonstrated:");
    println!("• ✅ Global log level control");
    println!("• ✅ Per-client log level control");
    println!("• ✅ Dynamic log level changes");
    println!("• ✅ Log suppression (OFF level)");
    println!("• ✅ Builder pattern integration");
    println!("• ✅ Backward compatibility");
    println!();

    Ok(())
}
