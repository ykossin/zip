//! Tests for extra fields support

use std::io::{Cursor, Read, Write};
use byteorder::{LittleEndian, WriteBytesExt};
use zip::{ZipWriter, ZipArchive, write::FileOptions, CompressionMethod};

#[test]
fn test_extra_fields_basic() {
    let mut buf = Vec::new();
    
    // Write archive with extra data
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored);
        
        zip.start_file_with_extra_data("test.txt", options).unwrap();
        // Write some extra data
        zip.write_u16::<LittleEndian>(0xbeef).unwrap();
        zip.write_u16::<LittleEndian>(4).unwrap();
        zip.write_all(b"test").unwrap();
        zip.end_extra_data().unwrap();
        zip.write_all(b"file content").unwrap();
        zip.finish().unwrap();
    }
    
    // Read archive and verify extra data
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let file = archive.by_name("test.txt").unwrap();
    
    // Verify extra data contains our custom field
    let extra_data = file.extra_data();
    assert!(extra_data.len() >= 8); // 2 bytes tag + 2 bytes length + 4 bytes data
    assert_eq!(&extra_data[4..8], b"test");
}

#[test]
fn test_extra_fields_multiple() {
    let mut buf = Vec::new();
    
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Stored);
        
        // File 1 with extra data
        zip.start_file_with_extra_data("file1.txt", options.clone()).unwrap();
        zip.write_u16::<LittleEndian>(0xbeef).unwrap();
        zip.write_u16::<LittleEndian>(5).unwrap();
        zip.write_all(b"data1").unwrap();
        zip.end_extra_data().unwrap();
        zip.write_all(b"content1").unwrap();
        
        // File 2 without extra data
        zip.start_file("file2.txt", options).unwrap();
        zip.write_all(b"content2").unwrap();
        
        zip.finish().unwrap();
    }
    
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    
    // Check file 1 has extra data
    {
        let file1 = archive.by_name("file1.txt").unwrap();
        let extra_data1 = file1.extra_data();
        assert!(extra_data1.len() >= 9);
    }
    
    // Check file 2 has no extra data (or minimal)
    {
        let file2 = archive.by_name("file2.txt").unwrap();
        let extra_data2 = file2.extra_data();
        // File 2 might have ZIP64 or other standard fields, but not our custom one
        assert!(extra_data2.len() < 9 || &extra_data2[0..2] != b"\xef\xbe");
    }
}

