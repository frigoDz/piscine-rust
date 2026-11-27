pub fn talking(text: &str) -> &str {
    let text = text.trim();

    if text.is_empty() {
        return "Just say something!";
    }

    let has_letter = text.chars().any(|c| c.is_alphabetic());
    let yelling = has_letter && text == text.to_uppercase();
    let question = text.ends_with('?');

    if yelling && question {
        "Quiet, I am thinking!"
    } else if yelling {
        "There is no need to yell, calm down!"
    } else if question {
        "Sure."
    } else {
        "Interesting"
    }
}
