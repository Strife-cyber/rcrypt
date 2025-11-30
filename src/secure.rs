use anyhow::Error;
use std::path::Path;
use std::sync::mpsc::Sender;
use super::{crypt, helpers, keys, zip};
use ::zip::CompressionMethod;

pub fn secure_folder(path: &str, password: &str) -> Result<(), Error> {
    secure_folder_with_progress(path, password, None)
}

pub fn secure_folder_with_progress(
    path: &str,
    password: &str,
    progress_sender: Option<Sender<(f32, String)>>,
) -> Result<(), Error> {
    secure_folder_with_progress_and_compression(path, password, progress_sender, true)
}

pub fn secure_folder_with_progress_and_compression(
    path: &str,
    password: &str,
    progress_sender: Option<Sender<(f32, String)>>,
    use_compression: bool,
) -> Result<(), Error> {
    let zip_path = helpers::to_zip_path(path);
    let zip_str = zip_path.to_string_lossy();

    // Zip folder (0% - 50%)
    let compression_method = if use_compression {
        Some(CompressionMethod::Deflated)
    } else {
        None
    };
    let zipper = zip::zipping::Zipper::new(compression_method);
    zipper.zip_dir_with_progress(path, &zip_str, progress_sender.clone(), 0.0, 0.5)?;

    // Derive key
    let salt = b"518904c6-1ff5-430f-a4be-f380b1d69e00";
    let key = keys::encryption_key::password_to_key(password, salt);

    // Encrypt zip (50% - 90%)
    let enc_path = zip_path.with_extension("enc");
    crypt::crypter::encrypt_zip_with_progress(&zip_str, &key, &enc_path.to_string_lossy(), progress_sender.clone(), 0.5, 0.9)?;

    // Delete intermediary zip generated (90% - 95%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.9, "Nettoyage...".to_string()));
    }
    helpers::remove_file(Path::new(&zip_path))
        .map_err(|e| anyhow::anyhow!(e))?;

    // Delete original folder safely (95% - 100%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.95, "Suppression de l'original...".to_string()));
    }
    helpers::remove_folder(Path::new(path))
        .map_err(|e| anyhow::anyhow!(e))?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((1.0, "Terminé !".to_string()));
    }

    Ok(())
}

pub fn secure_file(path: &str, password: &str) -> Result<(), Error> {
    secure_file_with_progress(path, password, None)
}

pub fn secure_file_with_progress(
    path: &str,
    password: &str,
    progress_sender: Option<Sender<(f32, String)>>,
) -> Result<(), Error> {
    secure_file_with_progress_and_compression(path, password, progress_sender, true)
}

pub fn secure_file_with_progress_and_compression(
    path: &str,
    password: &str,
    progress_sender: Option<Sender<(f32, String)>>,
    use_compression: bool,
) -> Result<(), Error> {
    let zip_path = helpers::to_zip_path(path);
    let zip_str = zip_path.to_string_lossy();

    // Zip file (0% - 50%)
    let compression_method = if use_compression {
        Some(CompressionMethod::Deflated)
    } else {
        None
    };
    let zipper = zip::zipping::Zipper::new(compression_method);
    zipper.zip_file_with_progress(path, &zip_str, progress_sender.clone(), 0.0, 0.5)?;

    // Derive key
    let salt = b"518904c6-1ff5-430f-a4be-f380b1d69e00";
    let key = keys::encryption_key::password_to_key(password, salt);

    // Encrypt zip (50% - 90%)
    let enc_path = zip_path.with_extension("enc");
    crypt::crypter::encrypt_zip_with_progress(&zip_str, &key, &enc_path.to_string_lossy(), progress_sender.clone(), 0.5, 0.9)?;

    // Delete intermediary zip generated (90% - 95%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.9, "Nettoyage...".to_string()));
    }
    helpers::remove_file(Path::new(&zip_path))
        .map_err(|e| anyhow::anyhow!(e))?;

    // Delete original file safely (95% - 100%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.95, "Suppression de l'original...".to_string()));
    }
    helpers::remove_file(Path::new(path))
        .map_err(|e| anyhow::anyhow!(e))?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((1.0, "Terminé !".to_string()));
    }

    Ok(())
}

pub fn remove_security(enc_path_str: &str, password: &str, dst_dir: &str) -> Result<(), Error> {
    remove_security_with_progress(enc_path_str, password, dst_dir, None)
}

pub fn remove_security_with_progress(
    enc_path_str: &str,
    password: &str,
    dst_dir: &str,
    progress_sender: Option<Sender<(f32, String)>>,
) -> Result<(), Error> {
    let enc_path = Path::new(enc_path_str);

    // Determine temporary ZIP path
    let zip_path = enc_path.with_extension("zip");

    // Derive key
    let salt = b"518904c6-1ff5-430f-a4be-f380b1d69e00";
    let key = keys::encryption_key::password_to_key(password, salt);

    // Decrypt .enc file to temporary ZIP (0% - 30%)
    crypt::crypter::decrypt_zip_with_progress(enc_path_str, &key, zip_path.to_str().unwrap(), progress_sender.clone(), 0.0, 0.3)?;

    // Unzip folder (30% - 90%)
    let zipper = zip::zipping::Zipper::new(None);
    zipper.unzip_with_progress(zip_path.to_str().unwrap(), dst_dir, progress_sender.clone(), 0.3, 0.9)?;

    // Delete encrypted file (90% - 95%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.9, "Nettoyage...".to_string()));
    }
    helpers::remove_file(&enc_path)
        .map_err(|e| anyhow::anyhow!(e))?;

    // Delete temporary ZIP (95% - 100%)
    if let Some(ref sender) = progress_sender {
        let _ = sender.send((0.95, "Suppression des fichiers temporaires...".to_string()));
    }
    helpers::remove_file(&zip_path)
        .map_err(|e| anyhow::anyhow!(e))?;

    if let Some(ref sender) = progress_sender {
        let _ = sender.send((1.0, "Terminé !".to_string()));
    }

    Ok(())
}
