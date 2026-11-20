use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut counts: HashMap<char, i32> = HashMap::new();

    for c in s1.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    for c in s2.chars() {
        *counts.entry(c).or_insert(0) -= 1;
    }

    counts.values().all(|&n| n == 0)
}
