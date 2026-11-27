pub fn stars(n: u32) -> String {
    let mut res = String::new();
    let mut lop = 1;
    for _ in 0..n{
        lop = lop * 2;
    }
    while lop >0 {
        res.push('*');
        lop -= 1;
    }
    res
}
