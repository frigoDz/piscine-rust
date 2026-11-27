pub fn is_pangram(s: &str) -> bool {
    let text = s.to_lowercase();

    for letter in 'a'..='z' {
        if !text.contains(letter) {
            return false;
        }
    }

    true
}
