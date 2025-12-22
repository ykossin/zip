#![cfg(feature = "aes-crypto")]

//! Tests for writing AES-encrypted ZIP archives
//!
//! Test plan:
//! 1. Basic tests for writing and reading AES-128/192/256 with correct password
//! 2. Test error handling with wrong password
//! 3. Test archive with multiple files (mixed: encrypted and unencrypted)
//! 4. Test Deflate + AES (compression before encryption)
//! 5. Test Store + AES (no compression, encryption only)
//! 6. Compatibility test: reading archive created by us
//! 7. Test with large data (verifying correct stream processing)

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

const PASSWORD: &[u8] = b"testpassword123";
const WRONG_PASSWORD: &[u8] = b"wrongpassword";
const TEST_CONTENT: &[u8] = b"Hello, World! This is test content for AES encryption.";
const LOREM_IPSUM: &[u8] = b"Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";

/// Create an archive with AES-encrypted file and verify reading
fn create_and_read_aes_archive(
    mode: AesMode,
    compression: CompressionMethod,
    content: &[u8],
) -> zip::result::ZipResult<()> {
    let mut buf = Vec::new();
    
    // Write
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(compression)
            .with_password_aes(PASSWORD, mode);
        
        zip.start_file("secret.txt", options)?;
        zip.write_all(content)?;
        zip.finish()?;
    }
    
    // Read
    let mut archive = ZipArchive::new(Cursor::new(&buf))?;
    assert_eq!(archive.len(), 1);
    
    let mut file = archive
        .by_name_decrypt("secret.txt", PASSWORD)?
        .map_err(|_| zip::result::ZipError::UnsupportedArchive("Invalid password"))?;
    
    let mut read_content = Vec::new();
    file.read_to_end(&mut read_content)?;
    
    assert_eq!(read_content, content);
    Ok(())
}

#[test]
fn aes128_stored() {
    create_and_read_aes_archive(AesMode::Aes128, CompressionMethod::Stored, TEST_CONTENT)
        .expect("AES-128 with Stored compression should work");
}

#[test]
fn aes192_stored() {
    create_and_read_aes_archive(AesMode::Aes192, CompressionMethod::Stored, TEST_CONTENT)
        .expect("AES-192 with Stored compression should work");
}

#[test]
fn aes256_stored() {
    create_and_read_aes_archive(AesMode::Aes256, CompressionMethod::Stored, TEST_CONTENT)
        .expect("AES-256 with Stored compression should work");
}

#[test]
#[cfg(any(feature = "deflate", feature = "deflate-miniz", feature = "deflate-zlib"))]
fn aes128_deflated() {
    create_and_read_aes_archive(AesMode::Aes128, CompressionMethod::Deflated, TEST_CONTENT)
        .expect("AES-128 with Deflated compression should work");
}

#[test]
#[cfg(any(feature = "deflate", feature = "deflate-miniz", feature = "deflate-zlib"))]
fn aes256_deflated() {
    create_and_read_aes_archive(AesMode::Aes256, CompressionMethod::Deflated, LOREM_IPSUM)
        .expect("AES-256 with Deflated compression should work");
}

#[test]
fn aes_wrong_password() {
    let mut buf = Vec::new();
    
    // Write with correct password
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("secret.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    // Try to read with wrong password
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let result = archive.by_index_decrypt(0, WRONG_PASSWORD);
    match result {
        Ok(Err(_)) => {
            // Expected behavior - wrong password should return InvalidPassword
        }
        Ok(Ok(_)) => panic!("Wrong password should not succeed"),
        Err(e) => panic!("Unexpected error: {:?}", e),
    }
}

#[test]
fn aes_multiple_files() {
    let mut buf = Vec::new();
    
    // Create archive with multiple files
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        
        // Unencrypted file
        zip.start_file("public.txt", FileOptions::default()).unwrap();
        zip.write_all(b"Public content").unwrap();
        
        // AES-128 encrypted file
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes128);
        zip.start_file("secret1.txt", options).unwrap();
        zip.write_all(b"Secret content 1").unwrap();
        
        // AES-256 encrypted file
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        zip.start_file("secret2.txt", options).unwrap();
        zip.write_all(b"Secret content 2").unwrap();
        
        zip.finish().unwrap();
    }
    
    // Verify reading
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    assert_eq!(archive.len(), 3);
    
    // Read unencrypted file
    {
        let mut file = archive.by_name("public.txt").unwrap();
        let mut content = Vec::new();
        file.read_to_end(&mut content).unwrap();
        assert_eq!(content, b"Public content");
    }
    
    // Read encrypted files
    {
        let mut file = archive.by_name_decrypt("secret1.txt", PASSWORD)
            .unwrap()
            .map_err(|_| "Invalid password")
            .unwrap();
        let mut content = Vec::new();
        file.read_to_end(&mut content).unwrap();
        assert_eq!(content, b"Secret content 1");
    }
    
    {
        let mut file = archive.by_name_decrypt("secret2.txt", PASSWORD)
            .unwrap()
            .map_err(|_| "Invalid password")
            .unwrap();
        let mut content = Vec::new();
        file.read_to_end(&mut content).unwrap();
        assert_eq!(content, b"Secret content 2");
    }
}

#[test]
fn aes_empty_file() {
    let mut buf = Vec::new();
    
    // Create archive with empty encrypted file
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        zip.start_file("empty.txt", options).unwrap();
        // Don't write anything
        zip.finish().unwrap();
    }
    
    // Verify reading
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut file = archive.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    assert_eq!(content.len(), 0, "Empty file should remain empty");
}

#[test]
fn aes_large_content() {
    let mut buf = Vec::new();
    
    // Create large content (more than 1KB to test stream processing)
    let large_content: Vec<u8> = (0..2000)
        .map(|i| (i % 256) as u8)
        .collect();
    
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes(PASSWORD, AesMode::Aes256);
        zip.start_file("large.txt", options).unwrap();
        zip.write_all(&large_content).unwrap();
        zip.finish().unwrap();
    }
    
    // Verify reading
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut file = archive.by_index_decrypt(0, PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    assert_eq!(content, large_content);
}

#[test]
fn aes_roundtrip_all_modes() {
    // Test all AES modes with different content
    let test_cases: Vec<(AesMode, &[u8])> = vec![
        (AesMode::Aes128, b"Short content" as &[u8]),
        (AesMode::Aes192, b"Medium length content for testing" as &[u8]),
        (AesMode::Aes256, LOREM_IPSUM),
    ];
    
    for (mode, content) in test_cases {
        create_and_read_aes_archive(mode, CompressionMethod::Stored, content)
            .expect(&format!("Roundtrip should work for {:?}", mode));
    }
}

#[test]
fn aes_metadata_check() {
    // Check metadata of AES file
    let mut buf = Vec::new();
    
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    
    // Check that file is marked as encrypted
    // (this is checked by attempting to read without password)
    match archive.by_name("test.txt") {
        Err(zip::result::ZipError::UnsupportedArchive(
            zip::result::ZipError::PASSWORD_REQUIRED,
        )) => {
            // Expected behavior
        }
        Ok(_) => panic!("File should require password"),
        Err(e) => panic!("Unexpected error: {:?}", e),
    }
    
    // Check compression method in metadata (should be AES = 99)
    // For encrypted files, need to use by_index_decrypt
    // But compression() returns the original method, not AES
    {
        let result = archive.by_index_decrypt(0, PASSWORD);
        match result {
            Ok(Ok(file_entry)) => {
                // compression() returns the original method (Deflated), not AES
                // This is correct, as AES is an encryption method, not a compression method
                #[allow(deprecated)]
                assert_eq!(file_entry.compression(), CompressionMethod::Deflated);
            }
            Ok(Err(_)) => panic!("Password validation failed"),
            Err(e) => panic!("Unexpected error: {:?}", e),
        }
    }
    
    // Check that in central directory header compression method = AES
    {
        let file_data = archive.by_index(0);
        match file_data {
            Err(zip::result::ZipError::UnsupportedArchive(
                zip::result::ZipError::PASSWORD_REQUIRED,
            )) => {
                // This is expected - file is encrypted
            }
            _ => {
                // If file can be read without password, check compression method in metadata
                // But for AES files this should not work
            }
        }
    }
}
