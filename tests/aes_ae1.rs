//! Tests for AE-1 encryption support

use std::io::{Cursor, Read, Write};
use zip::{ZipWriter, ZipArchive, write::FileOptions, AesMode, AesVendorVersion, CompressionMethod};

const PASSWORD: &[u8] = b"testpassword123";
const TEST_CONTENT: &[u8] = b"This is test content for AE-1 encryption";

#[test]
fn aes_ae1_write_and_read() {
    let mut buf = Vec::new();
    
    // Write with AE-1
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes_vendor(PASSWORD, AesMode::Aes256, AesVendorVersion::Ae1);
        
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    // Read with AE-1
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut file = archive.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    assert_eq!(content, TEST_CONTENT);
}

#[test]
fn aes_ae1_and_ae2_compatibility() {
    let mut buf_ae1 = Vec::new();
    let mut buf_ae2 = Vec::new();
    
    // Write with AE-1
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf_ae1));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes_vendor(PASSWORD, AesMode::Aes128, AesVendorVersion::Ae1);
        
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    // Write with AE-2
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf_ae2));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes(PASSWORD, AesMode::Aes128);
        
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    // Both should be readable
    let mut archive1 = ZipArchive::new(Cursor::new(&buf_ae1)).unwrap();
    let mut file1 = archive1.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut archive2 = ZipArchive::new(Cursor::new(&buf_ae2)).unwrap();
    let mut file2 = archive2.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content1 = Vec::new();
    let mut content2 = Vec::new();
    file1.read_to_end(&mut content1).unwrap();
    file2.read_to_end(&mut content2).unwrap();
    
    assert_eq!(content1, TEST_CONTENT);
    assert_eq!(content2, TEST_CONTENT);
}

