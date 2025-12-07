//! Extract ZIP archives with AES encryption support
//!
//! This example demonstrates how to extract files from ZIP archives,
//! including those encrypted with WinZip AES encryption.

use std::fs;
use std::io;

fn main() {
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename> [password]", args[0]);
        println!("  If password is provided, will attempt to decrypt encrypted files");
        return 1;
    }
    
    let fname = std::path::Path::new(&*args[1]);
    let password = args.get(2).map(|s| s.as_bytes());
    
    let file = match fs::File::open(fname) {
        Ok(f) => f,
        Err(e) => {
            println!("Error opening file: {}", e);
            return 1;
        }
    };

    let mut archive = match zip::ZipArchive::new(file) {
        Ok(a) => a,
        Err(e) => {
            println!("Error reading archive: {}", e);
            return 1;
        }
    };

    for i in 0..archive.len() {
        // Determine if password is required for this file
        let is_encrypted = {
            // Try to read without password to check if file is encrypted
            match archive.by_index(i) {
                Ok(_) => false, // File is not encrypted or password is not required
                Err(zip::result::ZipError::UnsupportedArchive(
                    zip::result::ZipError::PASSWORD_REQUIRED,
                )) => true,
                Err(e) => {
                    println!("Error checking file {}: {}", i, e);
                    continue;
                }
            }
        };
        
        let mut file = if is_encrypted {
            // File is encrypted, use password
            match password {
                Some(pwd) => {
                    match archive.by_index_decrypt(i, pwd) {
                        Ok(Ok(f)) => f,
                        Ok(Err(_)) => {
                            println!("File {}: wrong password", i);
                            continue;
                        }
                        Err(e) => {
                            println!("Error reading encrypted file {}: {}", i, e);
                            continue;
                        }
                    }
                }
                None => {
                    println!("File {} is encrypted, password required. Use: {} <file> <password>", i, args[0]);
                    continue;
                }
            }
        } else {
            // File is not encrypted
            match archive.by_index(i) {
                Ok(f) => f,
                Err(e) => {
                    println!("Error reading file {}: {}", i, e);
                    continue;
                }
            }
        };
        
        let outpath = match file.enclosed_name() {
            Some(path) => path.to_owned(),
            None => {
                println!("File {} has invalid path, skipping", i);
                continue;
            }
        };

        {
            let comment = file.comment();
            if !comment.is_empty() {
                println!("File {i} comment: {}", comment);
            }
        }

        if (*file.name()).ends_with('/') {
            println!("File {} extracted to \"{}\"", i, outpath.display());
            fs::create_dir_all(&outpath).unwrap_or_else(|e| {
                println!("Error creating directory: {}", e);
            });
        } else {
            println!(
                "File {} extracted to \"{}\" ({} bytes)",
                i,
                outpath.display(),
                file.size()
            );
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).unwrap_or_else(|e| {
                        println!("Error creating parent directory: {}", e);
                    });
                }
            }
            let mut outfile = match fs::File::create(&outpath) {
                Ok(f) => f,
                Err(e) => {
                    println!("Error creating file {}: {}", outpath.display(), e);
                    continue;
                }
            };
            if let Err(e) = io::copy(&mut file, &mut outfile) {
                println!("Error writing file {}: {}", outpath.display(), e);
                continue;
            }
        }

        // Get and Set permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            if let Some(mode) = file.unix_mode() {
                fs::set_permissions(&outpath, fs::Permissions::from_mode(mode)).unwrap_or_else(|e| {
                    println!("Error setting permissions: {}", e);
                });
            }
        }
    }

    0
}
