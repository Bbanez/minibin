pub fn to_pascal_case(s: &str) -> String {
    let mut s = s[0..1].to_uppercase() + &s[1..];
    let mut i = 0;
    while i < s.len() {
        let mut should_split = false;
        let c = s.chars().nth(i).unwrap();
        if c == '_' || c == '-' || c == ' ' {
            should_split = true;
        }
        if should_split {
            let a = s[0..i].to_string();
            s = a + &s[i + 1..i + 2].to_uppercase() + &s[i + 2..];
            i = i + 2;
        } else {
            i = i + 1;
        }
    }
    s
}

pub fn to_upper_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.char_indices() {
        // Go's implementation checks the previous byte, rather than the previous rune.
        if c.is_uppercase() && i > 0 {
            let previous = char::from(s.as_bytes()[i - 1]);
            if previous.is_lowercase() || previous.is_ascii_digit() {
                result.push('_');
            }
        }
        if c == '-' || c == ' ' {
            result.push('_');
        } else {
            let mut uppercase = c.to_uppercase();
            let first = uppercase.next().unwrap();
            // Go's unicode.ToUpper maps one rune to one rune.
            result.push(if uppercase.next().is_none() { first } else { c });
        }
    }
    result.replace("__", "_").trim_matches('_').to_string()
}
