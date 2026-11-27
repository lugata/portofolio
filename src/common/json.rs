// src/common/json.rs
// Zero-dependency JSON value extractors using Rust `std` only.
// Scans top-level object keys without being tricked by nested strings or whitespace.

/// Finds the slice starting right at the value token of a top-level object `key`.
fn find_top_level_value<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut depth = 0i32;

    while i < len {
        match bytes[i] {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            b'"' => {
                let (token, next_i) = parse_json_string(raw, i)?;
                i = next_i;
                if depth == 1 && token == key {
                    while i < len && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if i < len && bytes[i] == b':' {
                        i += 1;
                        while i < len && bytes[i].is_ascii_whitespace() {
                            i += 1;
                        }
                        return Some(&raw[i..]);
                    }
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// Parses a double-quoted JSON string starting at `start_quote`, returning unescaped string + next byte index.
fn parse_json_string(raw: &str, start_quote: usize) -> Option<(String, usize)> {
    let bytes = raw.as_bytes();
    if bytes.get(start_quote).copied() != Some(b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = start_quote + 1;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            return Some((out, i + 1));
        }
        if b == b'\\' {
            i += 1;
            let esc = *bytes.get(i)?;
            match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let hex = raw.get(i + 1..i + 5)?;
                    if let Ok(code) = u32::from_str_radix(hex, 16)
                        && let Some(ch) = char::from_u32(code)
                    {
                        out.push(ch);
                    }
                    i += 4;
                }
                other => out.push(other as char),
            }
            i += 1;
            continue;
        }
        let ch = raw[i..].chars().next()?;
        out.push(ch);
        i += ch.len_utf8();
    }
    None
}

/// Extracts a top-level string property from a JSON object payload.
pub fn extract_str(raw: &str, key: &str) -> Option<String> {
    let tail = find_top_level_value(raw, key)?;
    if !tail.starts_with('"') {
        return None;
    }
    let (val, _) = parse_json_string(tail, 0)?;
    Some(val)
}

/// Shared raw token extractor for top-level scalar values (`f32`, `u64`).
fn extract_scalar_token<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let tail = find_top_level_value(raw, key)?;
    let token_end = tail
        .find([',', '}', ']', ' ', '\t', '\n', '\r'])
        .unwrap_or(tail.len());
    Some(tail[..token_end].trim_matches('"'))
}

/// Extracts a finite `f32` property from a JSON object payload.
pub fn extract_f32(raw: &str, key: &str) -> Option<f32> {
    let num: f32 = extract_scalar_token(raw, key)?.parse().ok()?;
    num.is_finite().then_some(num)
}

/// Extracts a non-negative `u64` property from a JSON object payload.
pub fn extract_u64(raw: &str, key: &str) -> Option<u64> {
    extract_scalar_token(raw, key)?.parse().ok()
}

/// Extracts a boolean property from a JSON object payload.
pub fn extract_bool(raw: &str, key: &str) -> Option<bool> {
    let tail = find_top_level_value(raw, key)?;
    if tail.starts_with("true") {
        Some(true)
    } else if tail.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Extracts a string array `"key":["Rust","Axum"]` or comma-separated string `"key":"Rust, Axum"`.
pub fn extract_str_vec(raw: &str, key: &str) -> Option<Vec<String>> {
    let tail = find_top_level_value(raw, key)?;
    if tail.starts_with('[') {
        let mut items = Vec::new();
        let bytes = tail.as_bytes();
        let mut i = 1usize;
        while i < bytes.len() {
            match bytes[i] {
                b']' => return Some(items),
                b'"' => {
                    let (val, next_i) = parse_json_string(tail, i)?;
                    let trimmed = val.trim().to_string();
                    if !trimmed.is_empty() {
                        items.push(trimmed);
                    }
                    i = next_i;
                }
                _ => i += 1,
            }
        }
        return Some(items);
    }
    if tail.starts_with('"') {
        let (csv, _) = parse_json_string(tail, 0)?;
        let items: Vec<String> = csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        return Some(items);
    }
    None
}

/// Extracts all top-level `"key":"string"` entries in a single linear scan.
pub fn extract_str_map(raw: &str) -> Vec<(String, String)> {
    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut pairs = Vec::new();

    while i < len {
        match bytes[i] {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            b'"' => {
                let Some((token, mut next_i)) = parse_json_string(raw, i) else {
                    break;
                };
                if depth == 1 {
                    while next_i < len && bytes[next_i].is_ascii_whitespace() {
                        next_i += 1;
                    }
                    if next_i < len && bytes[next_i] == b':' {
                        next_i += 1;
                        while next_i < len && bytes[next_i].is_ascii_whitespace() {
                            next_i += 1;
                        }
                        if next_i < len && bytes[next_i] == b'"' {
                            let Some((val, end_i)) = parse_json_string(raw, next_i) else {
                                break;
                            };
                            pairs.push((token, val));
                            i = end_i;
                            continue;
                        }
                    }
                }
                i = next_i;
            }
            _ => i += 1,
        }
    }
    pairs
}
