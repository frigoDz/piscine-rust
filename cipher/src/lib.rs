#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String,
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut expected = String::new();

    for c in original.chars() {
        if c.is_ascii_lowercase() {
            // 'a' -> 'z', 'b' -> 'y', ...
            expected.push((b'z' - (c as u8 - b'a')) as char);
        } else if c.is_ascii_uppercase() {
            // 'A' -> 'Z', 'B' -> 'Y', ...
            expected.push((b'Z' - (c as u8 - b'A')) as char);
        } else {
            // digits, spaces and punctuation stay the same
            expected.push(c);
        }
    }

    if expected == ciphered {
        Ok(())
    } else {
        Err(CipherError { expected })
    }
}
