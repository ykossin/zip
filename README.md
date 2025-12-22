# zip-rs - ZIP Archive Library for Rust

Библиотека для работы с ZIP архивами на языке Rust. Поддерживает чтение и запись ZIP архивов с шифрованием WinZip AES.

This is a fork of the original [zip-rs](https://github.com/zip-rs/zip) repository.

## Features

- Reading and writing ZIP archives
- Support for various compression methods (Deflate, Store, Bzip2, Zstd)
- WinZip AES encryption (AES-128, AES-192, AES-256) with AE-1 and AE-2 support
- Automatic AE-1/AE-2 selection based on file size for optimal security
- Secure password handling with zeroize for memory cleanup
- Path security and normalization (protection against path traversal attacks)
- Extra fields support (Extended Timestamp, NTFS)
- ZipCrypto encryption (deprecated, insecure)
- ZIP64 support for large files
- Compatibility with system utilities (unzip, 7z, zip)

## Установка / Installation

Библиотека для работы с ZIP архивами на Rust. Добавьте в ваш `Cargo.toml`:

Add to your `Cargo.toml`:

```toml
[dependencies]
zip = { version = "0.6", features = ["aes-crypto"] }
```

## Быстрый старт / Quick Start

Примеры использования библиотеки для работы с ZIP архивами на Rust:

Examples of using the ZIP archive library for Rust:

### Creating an archive without encryption

```rust
use std::io::Write;
use zip::ZipWriter;
use zip::write::FileOptions;

let file = std::fs::File::create("archive.zip")?;
let mut zip = ZipWriter::new(file);

let options = FileOptions::default()
    .compression_method(zip::CompressionMethod::Deflated);
zip.start_file("file.txt", options)?;
zip.write_all(b"Hello, World!")?;
zip.finish()?;
```

### Creating an archive with AES encryption

```rust
use std::io::Write;
use zip::ZipWriter;
use zip::write::FileOptions;
use zip::{AesMode, CompressionMethod};

let file = std::fs::File::create("encrypted.zip")?;
let mut zip = ZipWriter::new(file);

let password = b"mypassword123";
let options = FileOptions::default()
    .compression_method(CompressionMethod::Deflated)
    .with_password_aes(password, AesMode::Aes256);

zip.start_file("secret.txt", options)?;
zip.write_all(b"Secret content")?;
zip.finish()?;
```

### Extracting an archive without encryption

```rust
use std::fs::File;
use zip::ZipArchive;

let file = File::open("archive.zip")?;
let mut archive = ZipArchive::new(file)?;

for i in 0..archive.len() {
    let mut file = archive.by_index(i)?;
    let outpath = file.enclosed_name()
        .ok_or("Invalid file path")?;
    
    let mut outfile = std::fs::File::create(outpath)?;
    std::io::copy(&mut file, &mut outfile)?;
}
```

### Extracting an archive with AES encryption

```rust
use std::fs::File;
use zip::ZipArchive;

let file = File::open("encrypted.zip")?;
let mut archive = ZipArchive::new(file)?;

let password = b"mypassword123";
let mut file = archive.by_index_decrypt(0, password)
    .map_err(|_| "Archive error")?
    .map_err(|_| "Invalid password")?;

let mut content = Vec::new();
file.read_to_end(&mut content)?;
println!("Content: {}", String::from_utf8_lossy(&content));
```

### Extracting a file by name

```rust
let mut file = archive.by_name_decrypt("secret.txt", password)
    .map_err(|_| "Archive error")?
    .map_err(|_| "Invalid password")?;
```

## AES Encryption Modes

- `AesMode::Aes128` - AES-128 (recommended for most cases)
- `AesMode::Aes192` - AES-192
- `AesMode::Aes256` - AES-256 (maximum security)

### AE-1 vs AE-2

The library supports both AE-1 and AE-2 encryption specifications:
- **AE-1**: Includes CRC check, recommended for larger files (>8KB)
- **AE-2**: No CRC check, used for smaller files to prevent CRC-based attacks

By default, the library automatically selects AE-1 for files larger than 8KB and AE-2 for smaller files. You can also explicitly choose the vendor version:

```rust
use zip::{AesMode, AesVendorVersion};
use zip::write::FileOptions;

let options = FileOptions::default()
    .with_password_aes_vendor(b"password", AesMode::Aes256, AesVendorVersion::Ae1);
```

## Примеры использования / Usage Examples

Примеры работы с ZIP архивами на Rust:

Examples of working with ZIP archives in Rust:

### Creating an archive from a directory

```bash
cargo run --example write_dir -- <directory> <output.zip>
```

### Extracting an archive

```bash
# Without encryption
cargo run --example extract -- archive.zip

# With AES encryption
cargo run --example extract_aes -- archive.zip password
```

## Compatibility

### WinZip AES Support

Our library provides full support for AES-128/192/256. 7-Zip (7z) also fully supports WinZip AES and is compatible with our implementation. However, Info-ZIP (zip/unzip) does not support WinZip AES and only works with ZipCrypto.

### Compatibility Testing

All compatibility tests are located in `tests/compatibility_tests.rs`:

- Creating archives with our library and opening with unzip/7z
- Creating archives with 7z and opening with our library
- Roundtrip tests (creating and opening with our library)

Run tests:
```bash
cargo test --features aes-crypto --test compatibility_tests
```

## Безопасность / Security

Библиотека для ZIP на Rust обеспечивает безопасную работу с архивами:

This Rust ZIP library provides secure archive handling:

The WinZip AES implementation conforms to the specification and uses proven cryptographic libraries (PBKDF2, AES-CTR, HMAC-SHA1).

- Uses PBKDF2-HMAC-SHA1 with 1000 iterations for key derivation
- AES in CTR mode for encryption
- HMAC-SHA1 for authentication (10 bytes auth code)
- Secure memory handling with zeroize for password and key cleanup
- Path security with automatic normalization and protection against path traversal attacks
- Automatic selection of AE-1 for larger files to provide additional CRC verification

## API Документация / API Documentation

Полная документация API библиотеки для ZIP на Rust доступна на:

Full API documentation for the Rust ZIP library is available at:

Full API documentation is available on [docs.rs](https://docs.rs/zip).

## License

MIT License

## Разработка / Development

Разработка библиотеки для ZIP на Rust:

Development of the Rust ZIP library:

### Running Tests

```bash
# All tests
cargo test --features aes-crypto

# AES tests only
cargo test --features aes-crypto --test aes_write

# Compatibility tests
cargo test --features aes-crypto --test compatibility_tests
```

### Building Examples

```bash
cargo build --examples --features aes-crypto
```

## Последние улучшения / Recent Improvements

Этот форк библиотеки для ZIP на Rust включает несколько улучшений по сравнению с оригинальным zip-rs:

This fork of the Rust ZIP library includes several enhancements over the original zip-rs:

- **Security improvements**: Zeroize integration for secure password/key cleanup, path traversal protection
- **AE-1 support**: Full support for both AE-1 and AE-2 encryption specifications with automatic selection
- **Extra fields**: Support for Extended Timestamp and NTFS extra fields
- **Updated dependencies**: Latest compatible versions of cryptographic libraries
- **Enhanced testing**: Comprehensive test suite including security and compatibility tests

## Notes

- WinZip AES encryption is only available when the `aes-crypto` feature is enabled
- Random salt generation uses the `getrandom` crate
- ZipCrypto support is maintained for backward compatibility but is not recommended for new projects
- Paths are automatically normalized and validated for security
- Files larger than 8KB automatically use AE-1 encryption for better security
