#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn check_data_start() {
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
    
    // Parse structure manually
    let lfh_start = buf.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let file_name_len = u16::from_le_bytes([buf[lfh_start + 26], buf[lfh_start + 27]]) as usize;
    let extra_field_len = u16::from_le_bytes([buf[lfh_start + 28], buf[lfh_start + 29]]) as usize;
    let calculated_data_start = lfh_start + 30 + file_name_len + extra_field_len;
    
    println!("LFH start: {}", lfh_start);
    println!("File name length: {}, Extra field length: {}", file_name_len, extra_field_len);
    println!("Calculated data_start: {}", calculated_data_start);
    if calculated_data_start < buf.len() {
        let end = (calculated_data_start + 20).min(buf.len());
        println!("First {} bytes at data_start: {:02x?}", end - calculated_data_start, &buf[calculated_data_start..end]);
    } else {
        println!("data_start ({}) is beyond buffer size ({})", calculated_data_start, buf.len());
    }
    
    // Now try to read and see what data_start ZipArchive uses
    let cursor = Cursor::new(buf);
    let mut archive = ZipArchive::new(cursor).unwrap();
    let file_data = archive.by_index(0);
    
    match file_data {
        Err(zip::result::ZipError::UnsupportedArchive(
            zip::result::ZipError::PASSWORD_REQUIRED,
        )) => {
            println!("✓ File correctly marked as encrypted");
        }
        _ => {
            panic!("File should require password");
        }
    }
}
