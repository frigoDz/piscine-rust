pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let n = c as f64;
    (c, n.exp(), n.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let result = a
        .split_whitespace()
        .map(|n| n.parse::<f64>().unwrap().exp().to_string())
        .collect::<Vec<String>>()
        .join(" ");

    (a, result)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let result = b.iter()
        .map(|n| (*n as f64).abs().ln())
        .collect();

    (b, result)
}
