pub fn number_logic(num: u32) -> bool {
    let text = num.to_string();
    let count = text.len() as u32;

    let mut sum: u64 = 0;
    for c in text.chars() {
        let digit = c.to_digit(10).unwrap() as u64;
        sum += digit.pow(count);
    }

    sum == num as u64
}
