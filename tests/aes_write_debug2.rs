#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn debug_aes_structure() {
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
    
    // Find local file header
    let lfh_start = buf.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let file_name_len = u16::from_le_bytes([buf[lfh_start + 26], buf[lfh_start + 27]]) as usize;
    let extra_field_len = u16::from_le_bytes([buf[lfh_start + 28], buf[lfh_start + 29]]) as usize;
    let data_start = lfh_start + 30 + file_name_len + extra_field_len;
    
    println!("Local header at: {}", lfh_start);
    println!("File name length: {}, Extra field length: {}", file_name_len, extra_field_len);
    println!("Data starts at: {}", data_start);
    println!("Salt (first 8 bytes): {:02x?}", &buf[data_start..data_start+8]);
    println!("Pwd verify (next 2 bytes): {:02x?}", &buf[data_start+8..data_start+10]);
    
    // Try to read
    let cursor = Cursor::new(buf);
    let mut archive = ZipArchive::new(cursor).unwrap();
    let result = archive.by_index_decrypt(0, password);
    match result {
        Ok(Ok(mut file)) => {
            let mut read_content = Vec::new();
            file.read_to_end(&mut read_content).unwrap();
            println!("✓ Successfully read: {:?}", read_content);
            assert_eq!(read_content, content);
        }
        Ok(Err(e)) => {
            panic!("Password validation failed: {:?}", e);
        }
        Err(e) => {
            panic!("Error: {:?}", e);
        }
    }
}
