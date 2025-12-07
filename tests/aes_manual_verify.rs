#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn manual_password_verify() {
    let password = b"test123";
    let content = b"Hello";
    
    let mut buf = Vec::new();
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(password, AesMode::Aes128);
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(content).unwrap();
        zip.finish().unwrap();
    }
    
    // Manually read salt and pwd_verify from archive
    let lfh_start = buf.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let file_name_len = u16::from_le_bytes([buf[lfh_start + 26], buf[lfh_start + 27]]) as usize;
    let extra_field_len = u16::from_le_bytes([buf[lfh_start + 28], buf[lfh_start + 29]]) as usize;
    let data_start = lfh_start + 30 + file_name_len + extra_field_len;
    
    let salt = &buf[data_start..data_start + 8];
    let pwd_verify_stored = &buf[data_start + 8..data_start + 10];
    
    println!("Salt from archive: {:02x?}", salt);
    println!("Pwd verify from archive: {:02x?}", pwd_verify_stored);
    
    // Now try to read using ZipArchive
    let cursor = Cursor::new(buf);
    let mut archive = ZipArchive::new(cursor).unwrap();
    
    // Get compressed_size from archive
    let compressed_size = {
        let file = archive.by_index(0);
        match file {
            Err(zip::result::ZipError::UnsupportedArchive(
                zip::result::ZipError::PASSWORD_REQUIRED,
            )) => {
                // We need to get compressed_size from the file data
                // Let's read it from central directory instead
                0 // Will get from CDE
            }
            _ => 0,
        }
    };
    
    // Try to decrypt
    let result = archive.by_index_decrypt(0, password);
    match result {
        Ok(Ok(mut file)) => {
            let mut read_content = Vec::new();
            file.read_to_end(&mut read_content).unwrap();
            assert_eq!(read_content, content);
            println!("✓ Successfully decrypted!");
        }
        Ok(Err(e)) => {
            panic!("Password validation failed: {:?}", e);
        }
        Err(e) => {
            panic!("Error: {:?}", e);
        }
    }
}
