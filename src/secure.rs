use anyhow::Error;
use std::path::Path;
use super::{crypt, helpers, keys, zip};

pub fn secure_folder(path: &str, password: &str) -> Result<(), Error> {
    let zip_path = helpers::to_zip_path(path);
    let zip_str = zip_path.to_string_lossy();

    // Zip folder
    let zipper = zip::zipping::Zipper::new(None);
    zipper.zip_dir(path, &zip_str)?;

    // Derive key
    let salt = b"518904c6-1ff5-430f-a4be-f380b1d69e00";
    let key = keys::encryption_key::password_to_key(password, salt);

    // Encrypt zip
    let enc_path = zip_path.with_extension("enc");
    crypt::crypter::encrypt_zip(&zip_str, &key, &enc_path.to_string_lossy())?;

    // Delete intermediary zip generated
    helpers::remove_file(Path::new(&zip_path))
        .map_err(|e| anyhow::anyhow!(e))?;

    // Delete original folder safely
    helpers::remove_folder(Path::new(path))
        .map_err(|e| anyhow::anyhow!(e))?;

    Ok(())
}

pub fn remove_security(enc_path_str: &str, password: &str, dst_dir: &str) -> Result<(), Error> {
    let enc_path = Path::new(enc_path_str);

    // Determine temporary ZIP path
    let zip_path = enc_path.with_extension("zip");

    // Derive key
    let salt = b"518904c6-1ff5-430f-a4be-f380b1d69e00";
    let key = keys::encryption_key::password_to_key(password, salt);

    // Decrypt .enc file to temporary ZIP
    crypt::crypter::decrypt_zip(enc_path_str, &key, zip_path.to_str().unwrap())?;

    // Unzip folder
    let zipper = zip::zipping::Zipper::new(None);
    zipper.unzip(zip_path.to_str().unwrap(), dst_dir)?;

    // Delete encrypted file
    helpers::remove_file(&enc_path)
        .map_err(|e| anyhow::anyhow!(e))?;

    // Delete temporary ZIP
    helpers::remove_file(&zip_path)
        .map_err(|e| anyhow::anyhow!(e))?;

    Ok(())
}
