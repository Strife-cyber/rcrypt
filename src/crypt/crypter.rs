use std::fs;
use std::fs::File;
use std::io::{Read, Write};
use rand::RngCore;
use anyhow::Error;
use aes_gcm::{Aes256Gcm, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use std::sync::mpsc::Sender;

pub fn encrypt_zip(zip_path: &str, key_bytes: &[u8; 32], output_path: &str) -> Result<(), Error> {
    encrypt_zip_with_progress(zip_path, key_bytes, output_path, None, 0.0, 1.0)
}

pub fn encrypt_zip_with_progress(
    zip_path: &str,
    key_bytes: &[u8; 32],
    output_path: &str,
    progress_sender: Option<Sender<(f32, String)>>,
    start_progress: f32,
    end_progress: f32,
) -> Result<(), Error> {
    // Pour AES-GCM, on doit charger tout en mémoire car c'est un chiffrement par bloc
    // Mais on peut quand même suivre la progression de la lecture et de l'écriture
    let file_size = std::fs::metadata(zip_path)?.len();
    
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.1, "Lecture du fichier...".to_string()));
    }
    
    let plain_text = fs::read(zip_path)?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.3, "Chiffrement en cours...".to_string()));
    }

    let cipher = Aes256Gcm::new_from_slice(key_bytes)?;

    let mut nonce_bytes = [0u8; 12];
    rand::rngs::ThreadRng::default().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher_text = cipher.encrypt(nonce, plain_text.as_ref())
        .map_err(|e| anyhow::anyhow!("Encrypt failed: {:?}", e))?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.8, "Écriture du fichier chiffré...".to_string()));
    }

    let mut output = Vec::new();
    output.extend_from_slice(&nonce_bytes);
    output.extend_from_slice(&cipher_text);

    fs::write(output_path, output)?;
    
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((end_progress, "Chiffrement terminé".to_string()));
    }
    
    Ok(())
}


pub fn decrypt_zip(enc_path: &str, key_bytes: &[u8; 32], output_path: &str) -> Result<(), Error> {
    decrypt_zip_with_progress(enc_path, key_bytes, output_path, None, 0.0, 1.0)
}

pub fn decrypt_zip_with_progress(
    enc_path: &str,
    key_bytes: &[u8; 32],
    output_path: &str,
    progress_sender: Option<Sender<(f32, String)>>,
    start_progress: f32,
    end_progress: f32,
) -> Result<(), Error> {
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.1, "Lecture du fichier chiffré...".to_string()));
    }
    
    let data = fs::read(enc_path)?;
    let (nonce_bytes, ciphertext) = data.split_at(12);

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.3, "Déchiffrement en cours...".to_string()));
    }

    let cipher = Aes256Gcm::new_from_slice(key_bytes)?;

    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("Decryption failed: {e}"))?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((start_progress + (end_progress - start_progress) * 0.8, "Écriture du fichier déchiffré...".to_string()));
    }

    fs::write(output_path, plaintext)?;
    
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((end_progress, "Déchiffrement terminé".to_string()));
    }
    
    Ok(())
}
