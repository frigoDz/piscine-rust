pub fn edit_distance(source: &str, target: &str) -> usize {
    let s: Vec<char> = source.chars().collect();
    let t: Vec<char> = target.chars().collect();
    let mut prev: Vec<usize> = (0..=t.len()).collect();

    for i in 1..=s.len() {
        let mut curr = vec![i; t.len() + 1];
        for j in 1..=t.len() {
            let cost = if s[i - 1] == t[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1)  
                .min(curr[j - 1] + 1)                
                .min(prev[j - 1] + cost);   
        }
        prev = curr;
    }
    prev[t.len()]
}
