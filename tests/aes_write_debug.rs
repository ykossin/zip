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
    
    // Read back - try by_index_decrypt directly
    let cursor = Cursor::new(buf.clone());
    let mut archive = ZipArchive::new(cursor).unwrap();
    println!("Archive has {} files", archive.len());
    
    println!("Attempting to decrypt with password using by_index_decrypt...");
    let result = archive.by_index_decrypt(0, password);
    match result {
        Ok(Ok(mut file)) => {
            let mut read_content = Vec::new();
            file.read_to_end(&mut read_content).unwrap();
            println!("Successfully read: {:?}", read_content);
            assert_eq!(read_content, content);
        }
        Ok(Err(e)) => {
            panic!("Password validation failed: {:?}", e);
        }
        Err(e) => {
            panic!("Error reading file: {:?}", e);
        }
    }
}

