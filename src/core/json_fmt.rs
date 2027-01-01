pub fn pretty_print_json(input: &str) -> String {
    let trimmed = input.trim();
    if !(trimmed.starts_with('{') || trimmed.starts_with('[')) {
        return input.to_string();
    }
    let mut out = String::with_capacity(trimmed.len() + 64);
    let mut indent = 0usize;
    let mut in_str = false;
    let mut escape = false;

    for ch in trimmed.chars() {
        if in_str {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_str = true;
                out.push(ch);
            }
            '{' | '[' => {
                out.push(ch);
                indent += 1;
                out.push('\n');
                for _ in 0..indent {
                    out.push_str("  ");
                }
            }
            '}' | ']' => {
                indent = indent.saturating_sub(1);
                out.push('\n');
                for _ in 0..indent {
                    out.push_str("  ");
                }
                out.push(ch);
            }
            ',' => {
                out.push(',');
                out.push('\n');
                for _ in 0..indent {
                    out.push_str("  ");
                }
            }
            ':' => {
                out.push_str(": ");
            }
            c if c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indents_json_preserving_strings() {
        let raw = r#"{"a":1,"b":["x:y",true]}"#;
        let pretty = pretty_print_json(raw);
        assert!(pretty.contains("{\n  \"a\": 1,\n  \"b\": [\n    \"x:y\",\n    true\n  ]\n}"));
    }
}
