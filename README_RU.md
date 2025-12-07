# zip-rs - ZIP архив библиотека для Rust

Библиотека для чтения и записи ZIP архивов на Rust с поддержкой WinZip AES шифрования.

## Возможности

- ✅ Чтение и запись ZIP архивов
- ✅ Поддержка различных методов сжатия (Deflate, Store, Bzip2, Zstd)
- ✅ **WinZip AES шифрование (AES-128, AES-192, AES-256)**
- ✅ ZipCrypto шифрование (устаревшее, небезопасное)
- ✅ ZIP64 поддержка для больших файлов
- ✅ Совместимость с системными утилитами (unzip, 7z, zip)

## Установка

Добавьте в `Cargo.toml`:

```toml
[dependencies]
zip = { version = "0.6", features = ["aes-crypto"] }
```

## Быстрый старт

### Создание архива без шифрования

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

### Создание архива с AES шифрованием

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

### Извлечение архива без шифрования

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

### Извлечение архива с AES шифрованием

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

### Извлечение файла по имени

```rust
let mut file = archive.by_name_decrypt("secret.txt", password)
    .map_err(|_| "Archive error")?
    .map_err(|_| "Invalid password")?;
```

## Режимы AES шифрования

- `AesMode::Aes128` - AES-128 (рекомендуется для большинства случаев)
- `AesMode::Aes192` - AES-192
- `AesMode::Aes256` - AES-256 (максимальная безопасность)

## Примеры использования

### Создание архива из директории

```bash
cargo run --example write_dir -- <directory> <output.zip>
```

### Извлечение архива

```bash
# Без шифрования
cargo run --example extract -- archive.zip

# С AES шифрованием
cargo run --example extract_aes -- archive.zip password
```

## Совместимость

### Поддержка WinZip AES:
- ✅ **Наша библиотека**: полная поддержка AES-128/192/256
- ✅ **7-Zip (7z)**: полная поддержка WinZip AES
- ❌ **Info-ZIP (zip/unzip)**: НЕ поддерживают WinZip AES (только ZipCrypto)

### Тестирование совместимости

Все тесты совместимости находятся в `tests/compatibility_tests.rs`:

- ✅ Создание архивов нашей библиотекой → открытие unzip/7z
- ✅ Создание архивов 7z → открытие нашей библиотекой
- ✅ Roundtrip тесты (создание → открытие нашей библиотекой)

Запуск тестов:
```bash
cargo test --features aes-crypto --test compatibility_tests
```

## Безопасность

⚠️ **Важно**: Реализация WinZip AES соответствует спецификации и использует проверенные криптографические библиотеки (PBKDF2, AES-CTR, HMAC-SHA1).

- Используется PBKDF2-HMAC-SHA1 с 1000 итерациями для вывода ключа
- AES в режиме CTR для шифрования
- HMAC-SHA1 для аутентификации (10 байт auth code)

## API документация

Полная документация API доступна на [docs.rs](https://docs.rs/zip).

## Лицензия

MIT License

## Разработка

### Запуск тестов

```bash
# Все тесты
cargo test --features aes-crypto

# Только AES тесты
cargo test --features aes-crypto --test aes_write

# Тесты совместимости
cargo test --features aes-crypto --test compatibility_tests
```

### Сборка примеров

```bash
cargo build --examples --features aes-crypto
```

## Примечания

- WinZip AES шифрование доступно только при включенном feature `aes-crypto`
- Для генерации случайных salt используется `getrandom` crate
- Поддержка ZipCrypto сохранена для обратной совместимости, но не рекомендуется для новых проектов

