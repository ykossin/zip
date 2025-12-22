//! Tests for path security and normalization

use zip::{ZipWriter, ZipArchive, write::FileOptions, CompressionMethod};
use std::io::{Cursor, Read, Write};

#[test]
fn test_path_traversal_protection() {
    let mut buf = Vec::new();
    
    // Try to create file with path traversal
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored);
        
        // This should fail
        let result = zip.start_file("../etc/passwd", options);
        assert!(result.is_err(), "Path traversal should be rejected");
    }
}

#[test]
fn test_path_normalization() {
    let mut buf = Vec::new();
    
    // Create file with normalized path
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored);
        
        // Path with redundant components should be normalized
        zip.start_file("test/./file.txt", options.clone()).unwrap();
        zip.write_all(b"content").unwrap();
        
        zip.start_file("test/../other/file.txt", options).unwrap();
        zip.write_all(b"content2").unwrap();
        
        zip.finish().unwrap();
    }
    
    // Verify paths are normalized
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let names: Vec<String> = archive.file_names().map(|s| s.to_string()).collect();
    
    // Paths should be normalized (no . or ..)
    for name in &names {
        assert!(!name.contains("/./"), "Path should not contain ./");
        assert!(!name.contains("/../"), "Path should not contain ../");
    }
}

#[test]
fn test_safe_paths() {
    let mut buf = Vec::new();
    
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored);
        
        // These should work
        zip.start_file("normal/file.txt", options.clone()).unwrap();
        zip.write_all(b"content").unwrap();
        
        zip.start_file("subdir/nested/file.txt", options).unwrap();
        zip.write_all(b"content2").unwrap();
        
        zip.finish().unwrap();
    }
    
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    assert_eq!(archive.len(), 2);
}

