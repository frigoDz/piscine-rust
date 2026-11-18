pub fn first_subword(mut s: String) -> String {
    for (i, c) in s.char_indices().skip(1) {
        if c == '_' || c.is_uppercase() {
            s.truncate(i);
            break;
        }
    }
    s
}
