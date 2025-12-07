#![cfg(feature = "aes-crypto")]

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

#[test]
fn verify_password_issue() {
    // Use the same password as in the test archive
    let password = b"helloworld";
    let content = b"Lorem ipsum dolor sit amet";
    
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
    
    // Try to read with the SAME password
    let cursor = Cursor::new(buf);
    let mut archive = ZipArchive::new(cursor).unwrap();
    let result = archive.by_index_decrypt(0, password);
    
    match result {
        Ok(Ok(mut file)) => {
            let mut read_content = Vec::new();
            file.read_to_end(&mut read_content).unwrap();
            assert_eq!(read_content, content);
            println!("✓ Successfully read with same password");
        }
        Ok(Err(e)) => {
            panic!("Password validation failed with SAME password: {:?}", e);
        }
        Err(e) => {
            panic!("Error: {:?}", e);
        }
    }
}
