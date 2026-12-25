//! Multi-line batch URL parser with validation and deduplication.

use crate::core::metadata::validate_url;
use std::collections::HashSet;

/// Parsed result of pasted text or a `.txt` URL list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BatchParseResult {
    pub valid: Vec<String>,
    pub duplicates: usize,
    pub invalid: Vec<String>,
}

/// Parse one URL per line, ignoring blanks and `#` comments.
pub fn parse_batch_urls(text: &str) -> BatchParseResult {
    let mut result = BatchParseResult::default();
    let mut seen: HashSet<String> = HashSet::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if validate_url(line).is_err() {
            result.invalid.push(line.to_string());
            continue;
        }
        if !seen.insert(line.to_string()) {
            result.duplicates += 1;
            continue;
        }
        result.valid.push(line.to_string());
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dedupes_and_validates() {
        let input = "\
# My batch list
https://www.youtube.com/watch?v=abc123
https://www.youtube.com/watch?v=abc123

https://pin.it/5YcxLpT7U
https://youtube.com/playlist?list=PL123&si=xyz
not-a-url
ftp://example.com/file
";
        let r = parse_batch_urls(input);
        assert_eq!(r.valid.len(), 3);
        assert_eq!(r.duplicates, 1);
        assert_eq!(r.invalid.len(), 2);
        assert_eq!(
            r.valid[2],
            "https://youtube.com/playlist?list=PL123&si=xyz"
        );
    }
}
