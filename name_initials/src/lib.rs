pub fn initials(names: Vec<&str>) -> Vec<String> {
    names.into_iter().map(|name| {
        let mut s = String::with_capacity(name.split_whitespace().count() * 3);

        for word in name.split_whitespace() {
            if !s.is_empty() {
                s.push(' ');
            }
            s.push(word.chars().next().unwrap());
            s.push('.');
        }

        s
    }).collect()
}
