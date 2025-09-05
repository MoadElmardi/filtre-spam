use tfhe::prelude::*;
use tfhe::{ConfigBuilder, generate_keys, set_server_key, FheAsciiString};

pub fn main() {
    let config = ConfigBuilder::default().build();
    let (cks, sks) = generate_keys(config);

    set_server_key(sks);

    let r = FheAsciiString::try_encrypt("Hello, spamM!", &cks).unwrap();
    let spam = FheAsciiString::try_encrypt("spam", &cks).unwrap();
    let is_spam = r.contains(&spam);

    assert!(is_spam.decrypt(&cks));
}