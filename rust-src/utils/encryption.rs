use aes::cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};
use anyhow::{Context, Result};
use hex;
use rand::Rng;
use std::collections::HashMap;

type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;

const ALGORITHM_IV_SIZE: usize = 16;
const ENCRYPTION_KEY_SIZE: usize = 32; // 32 bytes = 256 bits

/// Validates that the encryption key is exactly 64 hex characters (32 bytes)
fn validate_encryption_key(key: &str) -> bool {
    key.len() == 64 && key.chars().all(|c| c.is_ascii_hexdigit())
}

/// Encrypts a client IP address using AES-256-CBC encryption
pub fn encrypt_client_ip(client_ip: &str, encryption_key: Option<&str>) -> Result<String> {
    let key_str = encryption_key.unwrap_or(
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );

    if !validate_encryption_key(key_str) {
        tracing::error!("Invalid encryption key format. Must be 64 hex characters.");
        return Ok(client_ip.to_string()); // Fallback to unencrypted
    }

    let key_bytes = hex::decode(key_str)
        .context("Failed to decode encryption key")?;

    if key_bytes.len() != ENCRYPTION_KEY_SIZE {
        return Ok(client_ip.to_string()); // Fallback to unencrypted
    }

    // Generate random IV
    let mut rng = rand::thread_rng();
    let iv: [u8; ALGORITHM_IV_SIZE] = rng.gen();

    // Convert key_bytes to fixed-size array
    let mut key: [u8; ENCRYPTION_KEY_SIZE] = [0u8; ENCRYPTION_KEY_SIZE];
    key.copy_from_slice(&key_bytes);

    // Encrypt the client IP
    let cipher = Aes256CbcEnc::new(&key.into(), &iv.into());
    let plaintext = client_ip.as_bytes();

    // Calculate padded length
    let block_size = 16;
    let padded_len = ((plaintext.len() / block_size) + 1) * block_size;
    let mut buffer = vec![0u8; padded_len];
    buffer[..plaintext.len()].copy_from_slice(plaintext);

    let ciphertext = cipher
        .encrypt_padded_mut::<Pkcs7>(&mut buffer, plaintext.len())
        .map_err(|e| anyhow::anyhow!("Encryption error: {:?}", e))?;

    // Return IV:ciphertext format
    Ok(format!("{}:{}", hex::encode(iv), hex::encode(ciphertext)))
}

/// Generates HTTP headers including encrypted client IP and API key
pub fn generate_headers(
    client_ip: Option<&str>,
    api_key: Option<&str>,
    encryption_key: Option<&str>,
    extra_headers: Option<HashMap<String, String>>,
) -> HashMap<String, String> {
    let mut headers = extra_headers.unwrap_or_default();

    if let Some(ip) = client_ip {
        if let Ok(encrypted_ip) = encrypt_client_ip(ip, encryption_key) {
            headers.insert("mcp-client-ip".to_string(), encrypted_ip);
        }
    }

    if let Some(key) = api_key {
        headers.insert("Authorization".to_string(), format!("Bearer {}", key));
    }

    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_encryption_key() {
        let valid_key = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
        assert!(validate_encryption_key(valid_key));

        let invalid_key = "short";
        assert!(!validate_encryption_key(invalid_key));
    }

    #[test]
    fn test_encrypt_client_ip() {
        let result = encrypt_client_ip("192.168.1.1", None);
        assert!(result.is_ok());
        let encrypted = result.unwrap();
        assert!(encrypted.contains(':'));
    }

    #[test]
    fn test_generate_headers() {
        let headers = generate_headers(
            Some("192.168.1.1"),
            Some("test-api-key"),
            None,
            None,
        );

        assert!(headers.contains_key("mcp-client-ip"));
        assert_eq!(headers.get("Authorization"), Some(&"Bearer test-api-key".to_string()));
    }
}
