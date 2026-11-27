pub fn scytale_cipher(message: &str, i: usize) -> String {
    if i == 0 {
        return message.to_string();
    }

    let chars: Vec<char> = message.chars().collect();
    let rows = chars.len().div_ceil(i);
    let mut result = String::new();

    for col in 0..i {
        for row in 0..rows {
            let position = row * i + col;
            if position < chars.len() {
                result.push(chars[position]);
            } else {
                result.push(' ');
            }
        }
    }

    result.trim_end().to_string()
}
