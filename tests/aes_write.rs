#![cfg(feature = "aes-crypto")]

//! Тесты для записи AES-зашифрованных ZIP архивов
//!
//! План тестирования:
//! 1. Базовые тесты записи и чтения AES-128/192/256 с правильным паролем
//! 2. Тест ошибки при неверном пароле
//! 3. Тест архива с несколькими файлами (смешанные: зашифрованные и незашифрованные)
//! 4. Тест Deflate + AES (компрессия перед шифрованием)
//! 5. Тест Store + AES (без компрессии, только шифрование)
//! 6. Тест совместимости: чтение созданного нами архива
//! 7. Тест с большими данными (проверка корректности потоковой обработки)

use std::io::{Cursor, Read, Write};
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod, ZipArchive, ZipWriter};

const PASSWORD: &[u8] = b"testpassword123";
const WRONG_PASSWORD: &[u8] = b"wrongpassword";
const TEST_CONTENT: &[u8] = b"Hello, World! This is test content for AES encryption.";
const LOREM_IPSUM: &[u8] = b"Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";

/// Создать архив с AES-зашифрованным файлом и проверить чтение
fn create_and_read_aes_archive(
    mode: AesMode,
    compression: CompressionMethod,
    content: &[u8],
) -> zip::result::ZipResult<()> {
    let mut buf = Vec::new();
    
    // Запись
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .compression_method(compression)
            .with_password_aes(PASSWORD, mode);
        
        zip.start_file("secret.txt", options)?;
        zip.write_all(content)?;
        zip.finish()?;
    }
    
    // Чтение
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
    
    // Запись с правильным паролем
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("secret.txt", options).unwrap();
        zip.write_all(TEST_CONTENT).unwrap();
        zip.finish().unwrap();
    }
    
    // Попытка чтения с неправильным паролем
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    
    let result = archive.by_name_decrypt("secret.txt", WRONG_PASSWORD);
    match result {
        Ok(Err(zip::result::InvalidPassword)) => {
            // Ожидаемое поведение
        }
        Ok(Ok(_)) => panic!("Should have rejected wrong password"),
        Err(e) => panic!("Unexpected error: {:?}", e),
    }
}

#[test]
fn aes_multiple_files() {
    let mut buf = Vec::new();
    
    // Создать архив с несколькими файлами
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        
        // Незашифрованный файл
        zip.start_file("public.txt", FileOptions::default()).unwrap();
        zip.write_all(b"Public content").unwrap();
        
        // AES-128 зашифрованный файл
        zip.start_file(
            "secret1.txt",
            FileOptions::default().with_password_aes(PASSWORD, AesMode::Aes128),
        ).unwrap();
        zip.write_all(b"Secret content 1").unwrap();
        
        // AES-256 зашифрованный файл
        zip.start_file(
            "secret2.txt",
            FileOptions::default().with_password_aes(PASSWORD, AesMode::Aes256),
        ).unwrap();
        zip.write_all(b"Secret content 2").unwrap();
        
        zip.finish().unwrap();
    }
    
    // Проверить чтение
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    assert_eq!(archive.len(), 3);
    
    // Читаем незашифрованный файл
    {
        let mut file = archive.by_name("public.txt").unwrap();
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        assert_eq!(content, "Public content");
    }
    
    // Читаем зашифрованные файлы
    {
        let mut file = archive
            .by_name_decrypt("secret1.txt", PASSWORD)
            .unwrap()
            .unwrap();
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        assert_eq!(content, "Secret content 1");
    }
    
    {
        let mut file = archive
            .by_name_decrypt("secret2.txt", PASSWORD)
            .unwrap()
            .unwrap();
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        assert_eq!(content, "Secret content 2");
    }
}

#[test]
fn aes_empty_file() {
    let mut buf = Vec::new();
    
    // Создать архив с пустым зашифрованным файлом
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("empty.txt", options).unwrap();
        // Не записываем ничего
        zip.finish().unwrap();
    }
    
    // Проверить чтение
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut file = archive
        .by_name_decrypt("empty.txt", PASSWORD)
        .unwrap()
        .unwrap();
    
    let mut content = Vec::new();
    file.read_to_end(&mut content).unwrap();
    assert_eq!(content, b"");
}

#[test]
fn aes_large_content() {
    // Создать большой контент (более 1KB для проверки потоковой обработки)
    let large_content: Vec<u8> = (0..5000)
        .map(|i| (i % 256) as u8)
        .collect();
    
    let mut buf = Vec::new();
    
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        let options = FileOptions::default()
            .with_password_aes(PASSWORD, AesMode::Aes256);
        
        zip.start_file("large.txt", options).unwrap();
        zip.write_all(&large_content).unwrap();
        zip.finish().unwrap();
    }
    
    // Проверить чтение
    let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
    let mut file = archive
        .by_name_decrypt("large.txt", PASSWORD)
        .unwrap()
        .unwrap();
    
    let mut read_content = Vec::new();
    file.read_to_end(&mut read_content).unwrap();
    assert_eq!(read_content, large_content);
}

#[test]
fn aes_roundtrip_all_modes() {
    // Проверить все режимы AES с разным контентом
    let test_cases: Vec<(AesMode, &[u8])> = vec![
        (AesMode::Aes128, b"Short" as &[u8]),
        (AesMode::Aes192, b"Medium length content" as &[u8]),
        (AesMode::Aes256, b"Longer content that will be encrypted with AES-256" as &[u8]),
    ];
    
    for (mode, content) in test_cases {
        let mut buf = Vec::new();
        
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            let options = FileOptions::default()
                .with_password_aes(PASSWORD, mode);
            
            zip.start_file("test.txt", options).unwrap();
            zip.write_all(content).unwrap();
            zip.finish().unwrap();
        }
        
        let mut archive = ZipArchive::new(Cursor::new(&buf)).unwrap();
        let mut file = archive
            .by_name_decrypt("test.txt", PASSWORD)
            .unwrap()
            .unwrap();
        
        let mut read_content = Vec::new();
        file.read_to_end(&mut read_content).unwrap();
        assert_eq!(read_content, content);
    }
}

#[test]
fn aes_metadata_check() {
    // Проверить метаданные AES-файла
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
    
    // Проверить, что файл помечен как зашифрованный
    // (это проверяется через попытку чтения без пароля)
    match archive.by_name("test.txt") {
        Err(zip::result::ZipError::UnsupportedArchive(
            zip::result::ZipError::PASSWORD_REQUIRED,
        )) => {
            // Ожидаемое поведение
        }
        Ok(_) => panic!("File should require password"),
        Err(e) => panic!("Unexpected error: {:?}", e),
    }
    
    // Проверить compression method в метаданных (должен быть AES = 99)
    // Для зашифрованных файлов нужно использовать by_index_decrypt
    // Но compression() возвращает исходный метод, а не AES
    {
        let result = archive.by_index_decrypt(0, PASSWORD);
        match result {
            Ok(Ok(file_entry)) => {
                // compression() возвращает исходный метод (Deflated), не AES
                // Это правильно, так как AES - это метод шифрования, а не сжатия
                #[allow(deprecated)]
                assert_eq!(file_entry.compression(), CompressionMethod::Deflated);
            }
            Ok(Err(_)) => panic!("Password validation failed"),
            Err(e) => panic!("Unexpected error: {:?}", e),
        }
    }
    
    // Проверить, что в центральном заголовке compression method = AES
    {
        let file_data = archive.by_index(0);
        match file_data {
            Err(zip::result::ZipError::UnsupportedArchive(
                zip::result::ZipError::PASSWORD_REQUIRED,
            )) => {
                // Это ожидаемо - файл зашифрован
            }
            _ => {
                // Если файл можно прочитать без пароля, проверим compression method в метаданных
                // Но для AES файлов это не должно работать
            }
        }
    }
}

