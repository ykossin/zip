#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn debug_aes_write_read() {
    let password = b"test123";
    let content = b"Hello";
    
    let mut buf = Vec::new();
    
    // Write
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(password, AesMode::Aes128);
        
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(content).unwrap();
        zip.finish().unwrap();
    }
    
    println!("Archive size: {} bytes", buf.len());
    
    // Print first 100 bytes in hex
    println!("First 100 bytes:");
    for (i, chunk) in buf.iter().take(100).enumerate() {
        if i % 16 == 0 {
            print!("\n{:04x}: ", i);
        }
        print!("{:02x} ", chunk);
    }
    println!();
    
    // Read back
    let cursor = Cursor::new(buf.clone());
    let mut archive = ZipArchive::new(cursor).unwrap();
    println!("Archive has {} files", archive.len());
    
    let compressed_size;
    let uncompressed_size;
    {
        let file_entry = archive.by_index(0).unwrap();
        compressed_size = file_entry.compressed_size();
        uncompressed_size = file_entry.size();
        println!("File: {}, compressed_size: {}, uncompressed_size: {}", 
                 file_entry.name(), compressed_size, uncompressed_size);
    }
    
    let result = archive.by_name_decrypt("test.txt", password);
    match result {
        Ok(Ok(mut file)) => {
            let mut read_content = Vec::new();
            file.read_to_end(&mut read_content).unwrap();
            println!("Successfully read: {:?}", read_content);
            assert_eq!(read_content, content);
        }
        Ok(Err(_)) => {
            panic!("Password validation failed");
        }
        Err(e) => {
            panic!("Error: {:?}", e);
        }
    }
}

