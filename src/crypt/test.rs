use std::fs;
use rand::RngCore;
use tempfile::tempdir;
use super::crypter::{encrypt_zip, decrypt_zip};

fn generate_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    rand::rng().fill_bytes(&mut key);
    key
}

fn create_dummy_zip(path: &std::path::Path) {
    // Just create a small dummy "zip" file for testing
    fs::write(path, b"dummy zip content").unwrap();
}

#[test]
fn test_encrypt_decrypt_success() {
    let temp = tempdir().unwrap();
    let zip_path = temp.path().join("file.zip");
    let enc_path = temp.path().join("file.enc");
    let dec_path = temp.path().join("file_dec.zip");

    create_dummy_zip(&zip_path);

    let key = generate_key();

    // Encrypt
    encrypt_zip(zip_path.to_str().unwrap(), &key, enc_path.to_str().unwrap()).unwrap();

    // Ensure encrypted file exists
    assert!(enc_path.exists());

    // Decrypt
    decrypt_zip(enc_path.to_str().unwrap(), &key, dec_path.to_str().unwrap()).unwrap();

    // Ensure decrypted file exists and matches original
    let original = fs::read(zip_path).unwrap();
    let decrypted = fs::read(dec_path).unwrap();
    assert_eq!(original, decrypted);
}

#[test]
fn test_encrypted_file_differs_from_original() {
    let temp = tempdir().unwrap();
    let zip_path = temp.path().join("file.zip");
    let enc_path = temp.path().join("file.enc");

    create_dummy_zip(&zip_path);

    let key = generate_key();
    encrypt_zip(zip_path.to_str().unwrap(), &key, enc_path.to_str().unwrap()).unwrap();

    let original = fs::read(zip_path).unwrap();
    let encrypted = fs::read(enc_path).unwrap();

    // Encrypted file should NOT match the original
    assert_ne!(original, &encrypted[12..]); // skip nonce bytes
}

#[test]
fn test_decrypt_wrong_key_fails() {
    let temp = tempdir().unwrap();
    let zip_path = temp.path().join("file.zip");
    let enc_path = temp.path().join("file.enc");
    let dec_path = temp.path().join("file_dec.zip");

    create_dummy_zip(&zip_path);

    let key = generate_key();
    let wrong_key = generate_key();

    encrypt_zip(zip_path.to_str().unwrap(), &key, enc_path.to_str().unwrap()).unwrap();

    // Decrypt with wrong key should fail
    let result = decrypt_zip(enc_path.to_str().unwrap(), &wrong_key, dec_path.to_str().unwrap());
    assert!(result.is_err());
}