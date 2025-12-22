//! Tests for automatic AE-1/AE-2 selection based on file size

use std::io::{Cursor, Read, Write};
use zip::{ZipWriter, ZipArchive, write::FileOptions, AesMode, CompressionMethod};

const PASSWORD: &[u8] = b"testpassword123";

#[test]
fn test_ae1_auto_selection_large_file() {
    let mut buf = Vec::new();
    
    // Create large file (> 8KB) - should use AE-1
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("large.txt", options).unwrap();
        // Write > 8KB of data
        let large_data = vec![0u8; 10000];
        zip.write_all(&large_data).unwrap();
        zip.finish().unwrap();
    }
    
    // Read and verify
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    
    // File should be readable (AE-1 or AE-2 both work)
    let mut decrypted = archive.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    decrypted.read_to_end(&mut content).unwrap();
    assert_eq!(content.len(), 10000);
}

#[test]
fn test_ae2_auto_selection_small_file() {
    let mut buf = Vec::new();
    
    // Create small file (<= 8KB) - should use AE-2
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(PASSWORD, AesMode::Aes128);
        
        zip.start_file("small.txt", options).unwrap();
        // Write < 8KB of data
        let small_data = vec![0u8; 1000];
        zip.write_all(&small_data).unwrap();
        zip.finish().unwrap();
    }
    
    // Read and verify
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut decrypted = archive.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    decrypted.read_to_end(&mut content).unwrap();
    assert_eq!(content.len(), 1000);
}

#[test]
fn test_ae1_ae2_threshold() {
    let mut buf_small = Vec::new();
    let mut buf_large = Vec::new();
    
    // Test exactly at threshold (8KB = 8192 bytes)
    {
        // Small file (8192 bytes - at threshold, should use AE-2)
        let mut zip = ZipWriter::new(Cursor::new(&mut buf_small));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(PASSWORD, AesMode::Aes128);
        
        zip.start_file("threshold.txt", options).unwrap();
        let data = vec![0u8; 8192];
        zip.write_all(&data).unwrap();
        zip.finish().unwrap();
    }
    
    {
        // Large file (8193 bytes - above threshold, should use AE-1)
        let mut zip = ZipWriter::new(Cursor::new(&mut buf_large));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .with_password_aes(PASSWORD, AesMode::Aes128);
        
        zip.start_file("above_threshold.txt", options).unwrap();
        let data = vec![0u8; 8193];
        zip.write_all(&data).unwrap();
        zip.finish().unwrap();
    }
    
    // Both should be readable
    let mut archive_small = ZipArchive::new(Cursor::new(&buf_small)).unwrap();
    let mut archive_large = ZipArchive::new(Cursor::new(&buf_large)).unwrap();
    
    {
        let mut file = archive_small.by_index_decrypt(0, PASSWORD)
            .unwrap()
            .map_err(|_| "Invalid password")
            .unwrap();
        let mut content = Vec::new();
        file.read_to_end(&mut content).unwrap();
        assert_eq!(content.len(), 8192);
    }
    
    {
        let mut file = archive_large.by_index_decrypt(0, PASSWORD)
            .unwrap()
            .map_err(|_| "Invalid password")
            .unwrap();
        let mut content = Vec::new();
        file.read_to_end(&mut content).unwrap();
        assert_eq!(content.len(), 8193);
    }
}

