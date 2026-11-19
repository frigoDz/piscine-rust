pub fn delete_and_backspace(s: &mut String) {
    let mut result = String::with_capacity(s.len());
    let mut delete_next = 0;

    for c in s.chars() {
        match c {
            '-' => { result.pop(); }
            '+' => delete_next += 1,
            _ if delete_next > 0 => delete_next -= 1,
            _ => result.push(c),
        }
    }

    *s = result;
}

pub fn do_operations(v: &mut [String]) {
    for equation in v.iter_mut() {
        let (left, right, op) =
            if let Some((left, right)) = equation.split_once('+') {
                (left, right, '+')
            } else {
                let (left, right) = equation.split_once('-').unwrap();
                (left, right, '-')
            };

        let left = left.parse::<i32>().unwrap();
        let right = right.parse::<i32>().unwrap();

        let result = if op == '+' {
            left + right
        } else {
            left - right
        };

        *equation = result.to_string();
    }
}
