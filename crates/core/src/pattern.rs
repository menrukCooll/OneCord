pub fn find_pattern(haystack: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    if pattern.is_empty() || pattern.len() > haystack.len() { return None; }
    'outer: for i in 0..=(haystack.len() - pattern.len()) {
        for (j, expected) in pattern.iter().enumerate() {
            if let Some(b) = expected {
                if haystack[i + j] != *b { continue 'outer; }
            }
        }
        return Some(i);
    }
    None
}

pub fn find_ascii_anchor(section: &[u8], needle: &str) -> Option<usize> {
    let bytes = needle.as_bytes();
    if bytes.is_empty() || bytes.len() > section.len() { return None; }
    section.windows(bytes.len()).position(|w| w == bytes)
}
