//! Download verification utilities.
//!
//! Provides SHA-256 hashing and checksum verification for downloaded files.
//! This is used to verify file integrity after download.

use std::io;
use std::io::Read;
use std::path::Path;

/// A checksum value with its algorithm identifier.
#[derive(Debug, Clone)]
pub struct Checksum {
    /// Algorithm name, e.g. `"sha256"`.
    pub algorithm: &'static str,
    /// Hex-encoded hash string.
    pub hash: String,
}

/// Compute the SHA-256 hash of a file and return it as a hex string.
///
/// Reads the file in 64 KiB chunks to avoid loading large files entirely
/// into memory. Returns an `io::Error` if the file cannot be opened or read.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    use sha2::Digest;

    let file = std::fs::File::open(path)?;
    let mut reader = io::BufReader::with_capacity(64 * 1024, file);
    let mut hasher = sha2::Sha256::new();

    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let hash = hasher.finalize();
    Ok(hex::encode(hash))
}

/// Verify that a file's checksum matches the expected value.
///
/// Returns `true` if the file exists and its computed hash matches the
/// expected hash (case-insensitive hex comparison). Returns `false` if
/// the file cannot be read or the hash does not match.
pub fn verify_checksum(path: &Path, expected: &Checksum) -> bool {
    match sha256_file(path) {
        Ok(computed) => {
            // Case-insensitive comparison for hex strings.
            computed.eq_ignore_ascii_case(&expected.hash)
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    /// Known SHA-256 of the string "hello" (without trailing newline):
    /// `2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824`
    const HELLO_SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    #[test]
    fn test_sha256_known_content() {
        let dir = std::env::temp_dir();
        let path = dir.join("lazyterminal_test_known.txt");
        fs::write(&path, b"hello").unwrap();

        let result = sha256_file(&path);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), HELLO_SHA256);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_sha256_mismatch() {
        let dir = std::env::temp_dir();
        let path = dir.join("lazyterminal_test_mismatch.txt");
        fs::write(&path, b"hello").unwrap();

        let checksum = Checksum {
            algorithm: "sha256",
            hash: "0000000000000000000000000000000000000000000000000000000000000000".into(),
        };
        assert!(!verify_checksum(&path, &checksum));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_sha256_empty_file() {
        let dir = std::env::temp_dir();
        let path = dir.join("lazyterminal_test_empty.txt");
        fs::write(&path, b"").unwrap();

        // SHA-256 of empty input.
        let empty_sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

        let result = sha256_file(&path);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), empty_sha256);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_sha256_large_file() {
        let dir = std::env::temp_dir();
        let path = dir.join("lazyterminal_test_large.bin");

        // Create a 1 MiB file of repeating bytes.
        let chunk = [0xABu8; 64 * 1024];
        let mut file = fs::File::create(&path).unwrap();
        for _ in 0..16 {
            file.write_all(&chunk).unwrap();
        }
        drop(file);
// Expected SHA-256 of 1 MiB of 0xAB bytes (computed externally).
        let expected =
            "074c29674e21baa420ee0eca0d85b9283b0cfb3ac912da2098f6b3a7f8d6678f";

        let result = sha256_file(&path);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_sha256_missing_file() {
        let dir = std::env::temp_dir();
        let path = dir.join("lazyterminal_test_nonexistent.bin");

        let result = sha256_file(&path);
        assert!(result.is_err());
    }
}
