use std::fs::File;

use csv::Reader;
use tfhe::{ConfigBuilder, generate_keys, set_server_key, FheAsciiString};
use tfhe::prelude::*;

pub fn main() {
    let config = ConfigBuilder::default().build();
    let (cks, sks) = generate_keys(config);

    set_server_key(sks);

    let keywords = vec![
        FheAsciiString::try_encrypt("spam", &cks).unwrap(),
        FheAsciiString::try_encrypt("offer", &cks).unwrap(),
        FheAsciiString::try_encrypt("click", &cks).unwrap(),
        FheAsciiString::try_encrypt("win", &cks).unwrap(),
        FheAsciiString::try_encrypt("free", &cks).unwrap(),
        FheAsciiString::try_encrypt("urgent", &cks).unwrap(),
        FheAsciiString::try_encrypt("limited", &cks).unwrap(),
        FheAsciiString::try_encrypt("exclusive", &cks).unwrap(),
        FheAsciiString::try_encrypt("act now", &cks).unwrap(),
        FheAsciiString::try_encrypt("risk-free", &cks).unwrap(),
        FheAsciiString::try_encrypt("guaranteed", &cks).unwrap(),
        FheAsciiString::try_encrypt("money-back", &cks).unwrap(),
        FheAsciiString::try_encrypt("cash", &cks).unwrap(),
    ];

    let file = File::open("data/spam_ascii.csv").expect("Failed to open file");
    let mut rdr = Reader::from_reader(file);

    let mut total = 0;
    let mut correct = 0;
    let mut spam = 0;

    for result in rdr.records() {
        let record = result.expect("Failed to read record");
        let text = FheAsciiString::try_encrypt(record.get(1).unwrap(), &cks).unwrap();

        let mut is_spam = false;
        for keyword in &keywords {
            let filt = text.contains(keyword);
            let condition = filt.decrypt(&cks);

            if condition {
                is_spam = true;
                spam += 1;
                break;
            }
        }

        total += 1;
        if is_spam == (record.get(0).unwrap() == "spam") {
            correct += 1;
        }
    }

    let ham = total - spam;

    println!("Total: {}, Correct: {}, Accuracy: {:.2}%", total, correct, (correct as f64 / total as f64) * 100.0);
    println!("Spam: {:.2}%, Ham: {:.2}%", (spam as f64 / total as f64) * 100.0, (ham as f64 / total as f64) * 100.0);
}