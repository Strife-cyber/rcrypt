use sha2::Sha256;
use pbkdf2::pbkdf2_hmac;

pub fn password_to_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    let iterations = 100_000;
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, iterations, &mut key);
    key
}
