pub fn rotate(input: &str, key: i8) -> String {
    let shift = key.rem_euclid(26) as u8;
    let mut result = String::new();

    for c in input.chars() {
        if c.is_ascii_lowercase() {
            result.push(((c as u8 - b'a' + shift) % 26 + b'a') as char);
        } else if c.is_ascii_uppercase() {
            result.push(((c as u8 - b'A' + shift) % 26 + b'A') as char);
        } else {
            result.push(c);
        }
    }

    result
}
