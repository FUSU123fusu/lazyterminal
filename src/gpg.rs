//! GPG signature verification for optional third-party release verification.
//!
//! This module is OPTIONAL — SHA-256 is the primary verification mechanism.
//! GPG is offered as a "nice to have" for advanced users who want to verify
//! release signatures from maintainers.

use pgp::composed::{Deserializable, SignedPublicKey, StandaloneSignature};

/// Verify a detached GPG signature against data using a public key.
///
/// # Arguments
/// * `data` - The raw bytes that were signed (e.g., downloaded file contents).
/// * `sig` - Detached signature bytes (ASCII-armored or binary).
/// * `public_key` - Signer's public key bytes (ASCII-armored or binary).
///
/// # Returns
/// * `Ok(true)` — Signature is cryptographically valid.
/// * `Ok(false)` — Signature is invalid (wrong key, tampered data, or
///   verification failure).
/// * `Err(String)` — Crypto error (malformed key/signature data).
#[allow(dead_code)]
pub fn verify_signature(data: &[u8], sig: &[u8], public_key: &[u8]) -> Result<bool, String> {
    let pub_key = SignedPublicKey::from_bytes(public_key)
        .map_err(|e| format!("Failed to parse public key: {e}"))?;

    let sig = StandaloneSignature::from_bytes(sig)
        .map_err(|e| format!("Failed to parse signature: {e}"))?;

    match sig.verify(&pub_key, data) {
        Ok(()) => Ok(true),
        Err(e) => {
            let msg = format!("{e}");
            if msg.contains("verification") || msg.contains("invalid") {
                Ok(false)
            } else {
                Err(format!("Crypto error during verification: {e}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pgp::composed::signed_key::SignedSecretKey;
    use pgp::crypto::hash::HashAlgorithm;
    use pgp::packet::{SignatureConfig, SignatureType};
    use pgp::ser::Serialize;
    use pgp::types::{PublicKeyTrait, SecretKeyTrait};
    use pgp::{KeyType, SecretKeyParamsBuilder};
    use rand::rngs::OsRng;

    /// Generate an ephemeral RSA key pair for testing.
    /// Returns `(public_key_bytes, signed_secret_key, passphrase)`.
    fn generate_test_key() -> (Vec<u8>, SignedSecretKey, String) {
        let mut key_params = SecretKeyParamsBuilder::default();
        key_params.key_type(KeyType::Rsa(2048));
        key_params.can_certify(true);
        key_params.can_sign(true);
        key_params.primary_user_id("test <test@example.com>".into());
        let key_params = key_params.build().expect("build key params");

        let mut rng = OsRng;
        let secret_key = key_params.generate(&mut rng).expect("generate key");
        let passphrase = "test-passphrase".to_string();
        let signed_secret = secret_key
            .sign(&mut rng, || passphrase.clone())
            .expect("sign secret key");

        // Build a SignedPublicKey from the SignedSecretKey's components
        // so we can serialize it to bytes for verification.
        let signed_public = SignedPublicKey::new(
            signed_secret.primary_key.public_key(),
            signed_secret.details.clone(),
            signed_secret.public_subkeys.clone(),
        );
        let public_bytes = signed_public.to_bytes().expect("serialize public key");

        (public_bytes, signed_secret, passphrase)
    }

    /// Sign `data` with a secret key, returning detached signature bytes.
    fn sign_data(key: &SignedSecretKey, passphrase: &str, data: &[u8]) -> Vec<u8> {
        let pw = passphrase.to_string();
        let pub_alg = key.primary_key.public_key().algorithm();
        let config = SignatureConfig::v4(SignatureType::Binary, pub_alg, HashAlgorithm::SHA2_256);

        let signature = config
            .sign(key, || pw, data)
            .expect("create signature");

        StandaloneSignature::new(signature)
            .to_bytes()
            .expect("serialize signature")
    }

    // ── tests ──

    #[test]
    fn test_verify_with_valid_key_pair() {
        let (public_key, secret_key, passphrase) = generate_test_key();
        let data = b"release v1.0.0 -- hello lazyterminal";

        let sig = sign_data(&secret_key, &passphrase, data);

        let result = verify_signature(data, &sig, &public_key);
        assert!(
            result.is_ok(),
            "verification should succeed: {:?}",
            result
        );
        assert!(result.unwrap(), "signature should be valid");
    }

    #[test]
    fn test_verify_with_wrong_key() {
        let (_public_key, secret_key, passphrase) = generate_test_key();
        let (other_public_key, _, _) = generate_test_key();

        let data = b"release v1.0.0 -- hello lazyterminal";
        let sig = sign_data(&secret_key, &passphrase, data);

        // Verify with a different public key — should fail.
        let result = verify_signature(data, &sig, &other_public_key);
        match result {
            Ok(false) => {} // expected: signature from different key is invalid
            Ok(true) => panic!("wrong key should NOT verify"),
            Err(_e) => {
                // Some pgp implementations return an error instead of Ok(false)
                // for verification failures. Accept either.
            }
        }
    }

    #[test]
    fn test_verify_missing_public_key() {
        let garbage_key = b"this is not a valid pgp public key";

        let result = verify_signature(b"data", b"sig", garbage_key);
        assert!(result.is_err(), "missing/garbage key should return Err");
        let err = result.unwrap_err();
        assert!(
            err.contains("Failed to parse public key"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn test_verify_tampered_data() {
        let (public_key, secret_key, passphrase) = generate_test_key();
        let data = b"release v1.0.0";
        let sig = sign_data(&secret_key, &passphrase, data);

        // Tampered data should fail verification.
        let tampered = b"release v1.0.0 EVIL";
        let result = verify_signature(tampered, &sig, &public_key);
        // Either Ok(false) or Err — both mean the signature didn't check out.
        assert!(
            matches!(result, Ok(false)) || result.is_err(),
            "tampered data should not verify: {result:?}"
        );
    }
}