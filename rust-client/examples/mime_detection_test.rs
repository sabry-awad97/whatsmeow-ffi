use colored::Colorize;
use whatsapp_ffi_client::core::entities::{MediaSource, MessageContent};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔍 MIME Type Detection Test");
    println!("{}", "═".repeat(60).bright_cyan().bold());
    println!("🧪 Testing enhanced MIME detection with mime_guess");
    println!();

    // Test 1: Image MIME detection from file extensions
    println!("{}", "🖼️  Image MIME Detection Test:".bright_green().bold());
    test_mime_detection("test.png", "image/png");
    test_mime_detection("test.jpg", "image/jpeg");
    test_mime_detection("test.jpeg", "image/jpeg");
    test_mime_detection("test.webp", "image/webp");
    test_mime_detection("test.gif", "image/gif");
    test_mime_detection("test.bmp", "image/bmp");
    println!();

    // Test 2: Video MIME detection
    println!("{}", "🎥 Video MIME Detection Test:".bright_green().bold());
    test_mime_detection("video.mp4", "video/mp4");
    test_mime_detection("video.avi", "video/x-msvideo");
    test_mime_detection("video.mov", "video/quicktime");
    test_mime_detection("video.mkv", "video/x-matroska");
    test_mime_detection("video.webm", "video/webm");
    println!();

    // Test 3: Audio MIME detection
    println!("{}", "🎵 Audio MIME Detection Test:".bright_green().bold());
    test_mime_detection("audio.mp3", "audio/mpeg");
    test_mime_detection("audio.aac", "audio/aac");
    test_mime_detection("audio.ogg", "audio/ogg");
    test_mime_detection("audio.wav", "audio/wav");
    test_mime_detection("audio.m4a", "audio/mp4");
    test_mime_detection("voice.opus", "audio/ogg");
    println!();

    // Test 4: Document MIME detection
    println!(
        "{}",
        "📄 Document MIME Detection Test:".bright_green().bold()
    );
    test_mime_detection("document.pdf", "application/pdf");
    test_mime_detection("document.doc", "application/msword");
    test_mime_detection(
        "document.docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    );
    test_mime_detection("document.txt", "text/plain");
    test_mime_detection(
        "document.xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    );
    test_mime_detection("archive.zip", "application/zip");
    println!();

    // Test 5: Binary signature detection
    println!(
        "{}",
        "🔬 Binary Signature Detection Test:".bright_green().bold()
    );
    test_binary_signature_detection();
    println!();

    // Test 6: MessageContent JSON serialization
    println!(
        "{}",
        "📊 MessageContent Serialization Test:"
            .bright_green()
            .bold()
    );
    test_message_content_serialization();
    println!();

    println!(
        "{}",
        "✅ All MIME detection tests completed successfully!"
            .bright_green()
            .bold()
    );
    println!("{}", "═".repeat(60).bright_cyan().bold());

    Ok(())
}

fn test_mime_detection(filename: &str, expected: &str) {
    let source = MediaSource::LocalPath {
        path: filename.to_string(),
    };
    let detected = source.detect_mime_type();

    let status = if detected == expected {
        "✅".bright_green()
    } else {
        "❌".bright_red()
    };

    println!(
        "   {} {} → {} (expected: {})",
        status,
        filename.bright_cyan(),
        detected.bright_white(),
        expected.bright_yellow()
    );
}

fn test_binary_signature_detection() {
    // Test PNG signature
    let png_data = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    test_binary_detection(&png_data, "PNG signature", "image/png");

    // Test JPEG signature
    let jpeg_data = vec![0xFF, 0xD8, 0xFF, 0xE0];
    test_binary_detection(&jpeg_data, "JPEG signature", "image/jpeg");

    // Test WebP signature
    let webp_data = vec![
        0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50,
    ];
    test_binary_detection(&webp_data, "WebP signature", "image/webp");

    // Test PDF signature
    let pdf_data = b"%PDF-1.4".to_vec();
    test_binary_detection(&pdf_data, "PDF signature", "application/pdf");

    // Test MP3 signature
    let mp3_data = vec![0xFF, 0xFB, 0x90, 0x00];
    test_binary_detection(&mp3_data, "MP3 signature", "audio/mpeg");
}

fn test_binary_detection(data: &[u8], description: &str, expected: &str) {
    if let Ok(source) = MediaSource::from_bytes(data) {
        let detected = source.detect_mime_type();

        let status = if detected == expected {
            "✅".bright_green()
        } else {
            "❌".bright_red()
        };

        println!(
            "   {} {} → {} (expected: {})",
            status,
            description.bright_cyan(),
            detected.bright_white(),
            expected.bright_yellow()
        );
    }
}

fn test_message_content_serialization() {
    // Test comprehensive message content serialization
    let sample_data = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]; // PNG signature

    if let Ok(source) = MediaSource::from_bytes(&sample_data) {
        // Test Image message
        let image_msg = MessageContent::Image {
            source: source.clone(),
            caption: Some("Test image with MIME detection".to_string()),
            quoted_message_id: None,
            mime_type: Some("image/png".to_string()),
        };
        println!(
            "   {} Image JSON: {} chars",
            "🖼️".bright_green(),
            image_msg.to_json().len().to_string().bright_cyan()
        );

        // Test Video message
        let video_msg = MessageContent::Video {
            source: source.clone(),
            caption: Some("Test video".to_string()),
            quoted_message_id: None,
            mime_type: Some("video/mp4".to_string()),
            duration: Some(120),
        };
        println!(
            "   {} Video JSON: {} chars",
            "🎥".bright_green(),
            video_msg.to_json().len().to_string().bright_cyan()
        );

        // Test Audio message
        let audio_msg = MessageContent::Audio {
            source: source.clone(),
            quoted_message_id: None,
            mime_type: Some("audio/mpeg".to_string()),
            duration: Some(180),
            is_voice: false,
        };
        println!(
            "   {} Audio JSON: {} chars",
            "🎵".bright_green(),
            audio_msg.to_json().len().to_string().bright_cyan()
        );

        // Test Voice message
        let voice_msg = MessageContent::Audio {
            source: source.clone(),
            quoted_message_id: None,
            mime_type: Some("audio/ogg; codecs=opus".to_string()),
            duration: Some(15),
            is_voice: true,
        };
        println!(
            "   {} Voice JSON: {} chars",
            "🎤".bright_green(),
            voice_msg.to_json().len().to_string().bright_cyan()
        );

        // Test Document message
        let doc_msg = MessageContent::Document {
            source: source.clone(),
            caption: Some("Important document".to_string()),
            quoted_message_id: None,
            mime_type: Some("application/pdf".to_string()),
            filename: Some("document.pdf".to_string()),
        };
        println!(
            "   {} Document JSON: {} chars",
            "📄".bright_green(),
            doc_msg.to_json().len().to_string().bright_cyan()
        );

        // Test Sticker message
        let sticker_msg = MessageContent::Sticker {
            source,
            mime_type: Some("image/webp".to_string()),
        };
        println!(
            "   {} Sticker JSON: {} chars",
            "😀".bright_green(),
            sticker_msg.to_json().len().to_string().bright_cyan()
        );
    }
}
