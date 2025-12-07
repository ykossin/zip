#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn simple_aes_test() {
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
    
    // Parse structure
    let lfh_start = buf.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let lfh_compressed_size = u32::from_le_bytes([
        buf[lfh_start + 18], buf[lfh_start + 19],
        buf[lfh_start + 20], buf[lfh_start + 21],
    ]) as u64;
    
    // Find central directory entry
    let cde_start = buf.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    let cde_compressed_size = u32::from_le_bytes([
        buf[cde_start + 20], buf[cde_start + 21],
        buf[cde_start + 22], buf[cde_start + 23],
    ]) as u64;
    
    println!("Local compressed_size: {}", lfh_compressed_size);
    println!("CDE compressed_size: {}", cde_compressed_size);
    
    assert_eq!(lfh_compressed_size, cde_compressed_size, "Sizes should match");
    assert_eq!(lfh_compressed_size, 25, "For 'Hello' with AES-128, compressed_size should be 25");
    
    // Try to read
    let mut archive = ZipArchive::new(Cursor::new(buf)).unwrap();
    let mut file = archive.by_index_decrypt(0, password).unwrap().unwrap();
    let mut read_content = Vec::new();
    file.read_to_end(&mut read_content).unwrap();
    assert_eq!(read_content, content);
}
