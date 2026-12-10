pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let n = arr.len();

    if n <= 1 {
        return Vec::new();
    }

    let mut result = vec![1; n];

    let mut left = 1;
    for i in 0..n {
        result[i] = left;
        left *= arr[i];
    }

    let mut right = 1;
    for i in (0..n).rev() {
        result[i] *= right;
        right *= arr[i];
    }

    result
}
