#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

pub fn tokenize_shell(input: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match quote {
            Some('\'') => {
                if ch == '\'' {
                    quote = None;
                } else {
                    cur.push(ch);
                }
            }
            Some('"') => {
                if ch == '"' {
                    quote = None;
                } else if ch == '\\' {
                    if let Some(&next) = chars.peek() {
                        if matches!(next, '"' | '\\' | '$' | '`') {
                            if let Some(c) = chars.next() {
                                cur.push(c);
                            }
                        } else {
                            cur.push(ch);
                        }
                    } else {
                        cur.push(ch);
                    }
                } else {
                    cur.push(ch);
                }
            }
            None => {
                if ch == '\\' {
                    if let Some(&next) = chars.peek() {
                        if next == '\n' || next == '\r' {
                            chars.next();
                            if next == '\r' && chars.peek() == Some(&'\n') {
                                chars.next();
                            }
                            continue;
                        }
                        if let Some(c) = chars.next() {
                            cur.push(c);
                        }
                        in_token = true;
                    }
                } else if ch == '\'' || ch == '"' {
                    quote = Some(ch);
                    in_token = true;
                } else if ch.is_whitespace() {
                    if in_token {
                        tokens.push(std::mem::take(&mut cur));
                        in_token = false;
                    }
                } else {
                    cur.push(ch);
                    in_token = true;
                }
            }
            _ => {}
        }
    }
    if quote.is_some() {
        return Err("Unterminated quote in cURL command.".to_string());
    }
    if in_token {
        tokens.push(cur);
    }
    Ok(tokens)
}

pub fn parse_curl(cmd: &str) -> Result<ParsedRequest, String> {
    let tokens = tokenize_shell(cmd)?;
    if tokens.is_empty() {
        return Err("Empty cURL command.".to_string());
    }
    let mut method: Option<String> = None;
    let mut url: Option<String> = None;
    let mut headers = Vec::new();
    let mut body = String::new();

    let mut i = 0;
    if tokens[0].eq_ignore_ascii_case("curl") {
        i = 1;
    }

    while i < tokens.len() {
        let tok = &tokens[i];
        match tok.as_str() {
            "-X" | "--request" => {
                i += 1;
                if i < tokens.len() {
                    method = Some(tokens[i].to_ascii_uppercase());
                }
            }
            "-H" | "--header" => {
                i += 1;
                if i < tokens.len() {
                    if let Some((k, v)) = tokens[i].split_once(':') {
                        headers.push((k.trim().to_string(), v.trim().to_string()));
                    }
                }
            }
            "-d" | "--data" | "--data-raw" | "--data-binary" => {
                i += 1;
                if i < tokens.len() {
                    body = tokens[i].clone();
                    if method.is_none() {
                        method = Some("POST".to_string());
                    }
                }
            }
            "--url" => {
                i += 1;
                if i < tokens.len() {
                    url = Some(tokens[i].clone());
                }
            }
            _ if !tok.starts_with('-') && url.is_none() => {
                url = Some(tok.clone());
            }
            _ => {}
        }
        i += 1;
    }

    let url = url.ok_or_else(|| "No URL found in cURL command.".to_string())?;
    Ok(ParsedRequest {
        method: method.unwrap_or_else(|| "GET".to_string()),
        url,
        headers,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_curl_with_headers_and_body() {
        let cmd = r#"curl -X POST "https://api.example.com/v1/items" -H 'Authorization: Bearer tok' -H "Content-Type: application/json" -d '{"ok":true}'"#;
        let req = parse_curl(cmd).expect("parse curl");
        assert_eq!(req.method, "POST");
        assert_eq!(req.url, "https://api.example.com/v1/items");
        assert_eq!(req.headers.len(), 2);
        assert_eq!(req.body, r#"{"ok":true}"#);
    }
}
