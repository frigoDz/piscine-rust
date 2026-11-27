pub fn pig_latin(text: &str) -> String {
    let mut index = text.find(|c: char| "aeiou".contains(c)).unwrap_or(text.len());

    if index >= 2 && text[..index].ends_with('q') && text[index..].starts_with('u') {
        index += 1;
    }

    let (start, rest) = text.split_at(index);
    format!("{}{}ay", rest, start)
}
