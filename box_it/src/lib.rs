pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut result = Vec::new();

    for word in s.split_whitespace() {
        let number = match word.strip_suffix('k') {
            Some(digits) => digits.parse::<f64>().unwrap() * 1000.0,
            None => word.parse::<f64>().unwrap(),
        };
        result.push(Box::new(number.round() as u32));
    }

    result
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut result = Vec::new();

    for boxed in a {
        result.push(*boxed);
    }

    result
}
