pub fn get_diamond(c: char) -> Vec<String> {
    let n = (c as u8 - b'A') as usize;
    let width = 2 * n + 1;
    let mut top = Vec::new();

    for i in 0..=n {
        let letter = (b'A' + i as u8) as char;
        let mut line = String::new();
        for position in 0..width {
            if position == n - i || position == n + i {
                line.push(letter);
            } else {
                line.push(' ');
            }
        }
        top.push(line);
    }

    let mut bottom = top.clone();
    bottom.pop();
    bottom.reverse();
    top.extend(bottom);
    top
}
