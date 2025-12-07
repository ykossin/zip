#![cfg(feature = "aes-crypto")]

//! Compatibility tests with system utilities (unzip, 7z, zip)
//! 
//! These tests verify:
//! 1. Archives created by our library can be opened by system utilities
//! 2. Archives created by system utilities can be opened by our library

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

const TEST_CONTENT: &[u8] = b"Hello, World! This is test content for compatibility testing.";
const TEST_PASSWORD: &[u8] = b"testpassword123";

/// Check if a system command is available
fn check_command(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Read file contents into a vector
fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

/// Test 1: Create archive with our library (no password) → open with unzip
#[test]
#[cfg(not(target_os = "windows"))]
fn test_our_archive_no_password_unzip() {
    if !check_command("unzip") {
        eprintln!("unzip not found, skipping test");
        return;
    }

    let test_dir = Path::new("/tmp/zip_compat_test_1");
    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(test_dir).unwrap();

    let archive_path = test_dir.join("test_no_pwd.zip");
    
    // Create archive with our library
    {
        let file = fs::File::create(&archive_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated);
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }

    // Extract with unzip
    let extract_dir = test_dir.join("extracted");
    fs::create_dir_all(&extract_dir).unwrap();
    
    let output = Command::new("unzip")
        .arg("-q")
        .arg(&archive_path)
        .arg("-d")
        .arg(&extract_dir)
        .output()
        .unwrap();

    assert!(output.status.success(), "unzip failed: {}", 
            String::from_utf8_lossy(&output.stderr));

    // Verify contents
    let extracted_file = extract_dir.join("test.txt");
    assert!(extracted_file.exists(), "Extracted file should exist");
    let content = read_file(&extracted_file).unwrap();
    assert_eq!(content, TEST_CONTENT, "Content should match");

    let _ = fs::remove_dir_all(test_dir);
}

/// Test 2: Create archive with our library (AES password) → open with 7z
#[test]
#[cfg(not(target_os = "windows"))]
fn test_our_archive_aes_password_7z() {
    if !check_command("7z") {
        eprintln!("7z not found, skipping test");
        return;
    }

    let test_dir = Path::new("/tmp/zip_compat_test_2");
    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(test_dir).unwrap();

    let archive_path = test_dir.join("test_aes.zip");
    
    // Create archive with our library using AES-256
    {
        let file = fs::File::create(&archive_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes(TEST_PASSWORD, AesMode::Aes256);
        zip.start_file("secret.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }

    // Extract with 7z
    let extract_dir = test_dir.join("extracted");
    fs::create_dir_all(&extract_dir).unwrap();
    
    // 7z requires password via stdin or -p option
    let mut child = Command::new("7z")
        .arg("x")
        .arg("-y")
        .arg(format!("-p{}", String::from_utf8_lossy(TEST_PASSWORD)))
        .arg(&archive_path)
        .arg(format!("-o{}", extract_dir.display()))
        .spawn()
        .unwrap();

    let status = child.wait().unwrap();
    assert!(status.success(), "7z should extract AES encrypted archive");

    // Verify contents
    let extracted_file = extract_dir.join("secret.txt");
    assert!(extracted_file.exists(), "Extracted file should exist");
    let content = read_file(&extracted_file).unwrap();
    assert_eq!(content, TEST_CONTENT, "Content should match");

    let _ = fs::remove_dir_all(test_dir);
}

/// Test 3: Create archive with zip utility → open with our library
#[test]
#[cfg(not(target_os = "windows"))]
fn test_system_zip_no_password_our_lib() {
    if !check_command("zip") {
        eprintln!("zip not found, skipping test");
        return;
    }

    let test_dir = Path::new("/tmp/zip_compat_test_3");
    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(test_dir).unwrap();

    let test_file = test_dir.join("input.txt");
    fs::write(&test_file, TEST_CONTENT).unwrap();

    let archive_path = test_dir.join("test.zip");
    
    // Create archive with system zip utility
    let output = Command::new("zip")
        .arg("-q")
        .arg(&archive_path)
        .arg(&test_file)
        .output()
        .unwrap();

    assert!(output.status.success(), "zip failed: {}", 
            String::from_utf8_lossy(&output.stderr));

    // Open with our library
    let file = fs::File::open(&archive_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    
    assert_eq!(archive.len(), 1, "Archive should contain 1 file");
    
    let mut file = archive.by_index(0).unwrap();
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    
    assert_eq!(content, TEST_CONTENT, "Content should match");

    let _ = fs::remove_dir_all(test_dir);
}

/// Test 4: Create archive with 7z (AES password) → open with our library
#[test]
#[cfg(not(target_os = "windows"))]
fn test_system_7z_aes_password_our_lib() {
    if !check_command("7z") {
        eprintln!("7z not found, skipping test");
        return;
    }

    let test_dir = Path::new("/tmp/zip_compat_test_4");
    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(test_dir).unwrap();

    let test_file = test_dir.join("secret.txt");
    fs::write(&test_file, TEST_CONTENT).unwrap();

    let archive_path = test_dir.join("test_aes.zip");
    
    // Create archive with 7z using AES encryption
    // 7z uses -p for password and -mem=AES256 for AES encryption
    let output = Command::new("7z")
        .arg("a")
        .arg("-tzip")
        .arg(format!("-p{}", String::from_utf8_lossy(TEST_PASSWORD)))
        .arg("-mem=AES256")
        .arg("-y")
        .arg(&archive_path)
        .arg(&test_file)
        .output()
        .unwrap();

    assert!(output.status.success(), "7z failed: {}", 
            String::from_utf8_lossy(&output.stderr));

    // Open with our library
    let file = fs::File::open(&archive_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    
    assert_eq!(archive.len(), 1, "Archive should contain 1 file");
    
    // Try without password (should require password)
    match archive.by_index(0) {
        Err(zip::result::ZipError::UnsupportedArchive(
            zip::result::ZipError::PASSWORD_REQUIRED,
        )) => {
            // Expected behavior
        }
        Ok(_) => panic!("Archive should require password"),
        Err(e) => panic!("Unexpected error: {:?}", e),
    }

    // Try with password
    let mut file = archive.by_index_decrypt(0, TEST_PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    
    assert_eq!(content, TEST_CONTENT, "Content should match");

    let _ = fs::remove_dir_all(test_dir);
}

/// Test 5: Create archive with our library (AES) → open with our library (roundtrip)
#[test]
fn test_our_aes_roundtrip() {
    let test_dir = Path::new("/tmp/zip_compat_test_5");
    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(test_dir).unwrap();

    let archive_path = test_dir.join("roundtrip.zip");
    
    // Create
    {
        let file = fs::File::create(&archive_path).unwrap();
        let mut zip = ZipWriter::new(file);
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .with_password_aes(TEST_PASSWORD, AesMode::Aes256);
        zip.start_file("test.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }

    // Open
    let file = fs::File::open(&archive_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    
    let mut file = archive.by_index_decrypt(0, TEST_PASSWORD)
        .unwrap()
        .map_err(|_| "Invalid password")
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    
    assert_eq!(content, TEST_CONTENT, "Roundtrip should preserve content");

    let _ = fs::remove_dir_all(test_dir);
}
