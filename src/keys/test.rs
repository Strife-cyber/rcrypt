use super::encryption_key::password_to_key;

#[test]
fn test_password_to_key_consistency() {
    let password = "correct horse battery staple";
    let salt = b"random_salt";

    let key1 = password_to_key(password, salt);
    let key2 = password_to_key(password, salt);

    // Same password + salt => same key
    assert_eq!(key1, key2);

    // Check key length
    assert_eq!(key1.len(), 32);
}

#[test]
fn test_password_to_key_diff_salts() {
    let password = "password123";
    let salt1 = b"salt_one";
    let salt2 = b"salt_two";

    let key1 = password_to_key(password, salt1);
    let key2 = password_to_key(password, salt2);

    // Different salts produce different keys
    assert_ne!(key1, key2);
}

#[test]
fn test_password_to_key_diff_passwords() {
    let salt = b"same_salt";
    let key1 = password_to_key("password1", salt);
    let key2 = password_to_key("password2", salt);

    // Different passwords produce different keys
    assert_ne!(key1, key2);
}
