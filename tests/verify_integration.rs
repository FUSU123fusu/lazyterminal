//! Integration tests for checksum verification.
//!
//! These tests exercise the public API of the `verify_download` module
//! using real temp files. No network access is required.

use lazyterminal::verify_download::*;

/// Known SHA-256 of the string "hello" (no trailing newline):
/// `2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824`
const HELLO_SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// Helper: create a temp file with the given content and return its path.
fn create_temp_file(content: &[u8]) -> (std::path::PathBuf, std::fs::File) {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("lazyterminal_integration_{}", uuidish()));
    let file = std::fs::File::create(&path).unwrap();
    std::io::Write::write_all(&mut &file, content).unwrap();
    (path, file)
}

/// Generate a short unique-ish suffix to avoid collisions between test runs.
fn uuidish() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:x}", nanos & 0xFFFF_FFFF_FFFF_FFFFu128)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn test_sha256_valid_file() {
    let (path, _file) = create_temp_file(b"hello");

    let result = sha256_file(&path);
    assert!(result.is_ok(), "sha256_file should succeed for a valid file");
    assert_eq!(
        result.unwrap(),
        HELLO_SHA256,
        "SHA-256 of 'hello' should match the known hash"
    );

    // Also verify that verify_checksum returns true for the correct hash.
    let checksum = Checksum {
        algorithm: "sha256",
        hash: HELLO_SHA256.to_string(),
    };
    assert!(
        verify_checksum(&path, &checksum),
        "verify_checksum should return true for matching hash"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn test_sha256_tampered_file() {
    let (path, _file) = create_temp_file(b"original content");

    // Compute the hash of the original content.
    let original_hash = sha256_file(&path).expect("sha256_file should succeed");
    let checksum = Checksum {
        algorithm: "sha256",
        hash: original_hash,
    };

    // Verify the original file passes.
    assert!(
        verify_checksum(&path, &checksum),
        "original file should verify correctly"
    );

    // Tamper with the file: overwrite with different content.
    std::fs::write(&path, b"tampered content").expect("write tampered content");

    // Now verification should fail — the hash no longer matches.
    assert!(
        !verify_checksum(&path, &checksum),
        "tampered file should NOT pass verification"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn test_sha256_missing_file() {
    let dir = std::env::temp_dir();
    let path = dir.join("lazyterminal_integration_nonexistent.bin");

    // Ensure the file does NOT exist.
    let _ = std::fs::remove_file(&path);

    let result = sha256_file(&path);
    assert!(
        result.is_err(),
        "sha256_file should return Err for a missing file"
    );
}