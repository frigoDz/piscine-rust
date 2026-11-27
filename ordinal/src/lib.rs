pub fn num_to_ordinal(x: u32) -> String {
    let ending = match (x % 100, x % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };

    format!("{}{}", x, ending)
}
