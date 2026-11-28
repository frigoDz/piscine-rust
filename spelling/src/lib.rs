const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
    "nineteen",
];

const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn spell_under_100(n: u64) -> String {
    if n < 20 {
        ONES[n as usize].to_string()
    } else if n % 10 == 0 {
        TENS[(n / 10) as usize].to_string()
    } else {
        format!("{}-{}", TENS[(n / 10) as usize], ONES[(n % 10) as usize])
    }
}

fn spell_under_1000(n: u64) -> String {
    if n < 100 {
        spell_under_100(n)
    } else if n % 100 == 0 {
        format!("{} hundred", ONES[(n / 100) as usize])
    } else {
        format!("{} hundred {}", ONES[(n / 100) as usize], spell_under_100(n % 100))
    }
}

pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n == 1_000_000 {
        return "one million".to_string();
    }
    if n < 1000 {
        return spell_under_1000(n);
    }
    if n % 1000 == 0 {
        return format!("{} thousand", spell_under_1000(n / 1000));
    }
    format!("{} thousand {}", spell_under_1000(n / 1000), spell_under_1000(n % 1000))
}
