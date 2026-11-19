pub fn arrange_phrase(phrase: &str) -> String {
    let mut words: Vec<&str> = phrase.split_whitespace().collect();
    words.sort_by_key(|w| w.chars().find(|c| c.is_ascii_digit()).unwrap());

    let mut result = String::with_capacity(phrase.len());
    for w in words {
        if !result.is_empty() {
            result.push(' ');
        }
        result.extend(w.chars().filter(|c| !c.is_ascii_digit()));
    }
    result
}
