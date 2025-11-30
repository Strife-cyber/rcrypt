use std::fs;
use rand::RngCore;
use anyhow::Error;
use aes_gcm::{Aes256Gcm, Nonce};
use aes_gcm::aead::{Aead, KeyInit};

pub fn encrypt_zip(zip_path: &str, key_bytes: &[u8; 32], output_path: &str) -> Result<(), Error> {
    let plain_text = fs::read(zip_path)?;

    let cipher = Aes256Gcm::new_from_slice(key_bytes)?;

    let mut nonce_bytes = [0u8; 12];
    rand::rngs::ThreadRng::default().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher_text = cipher.encrypt(nonce, plain_text.as_ref())
        .map_err(|e| anyhow::anyhow!("Encrypt failed: {:?}", e))?;

    let mut output = Vec::new();
    output.extend_from_slice(&nonce_bytes);
    output.extend_from_slice(&cipher_text);

    fs::write(output_path, output)?;
    Ok(())
}


pub fn decrypt_zip(enc_path: &str, key_bytes: &[u8; 32], output_path: &str) -> Result<(), Error> {
    let data = fs::read(enc_path)?;
    let (nonce_bytes, ciphertext) = data.split_at(12);

    let cipher = Aes256Gcm::new_from_slice(key_bytes)?;

    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("Decryption failed: {e}"))?;

    fs::write(output_path, plaintext)?;
    Ok(())
}
