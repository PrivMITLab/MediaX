//! Streaming file integrity verification using SHA-256 (reuses `sha2`).

use crate::error::Result;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Compute the lowercase hex SHA-256 digest of a file using a 64 KB buffer.
pub fn compute_sha256(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{:02x}", b);
    }
    Ok(hex)
}

/// Compare a file's SHA-256 against an expected hex string (case-insensitive).
pub fn verify_sha256(path: &Path, expected_hex: &str) -> Result<bool> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(false);
    }
    let actual = compute_sha256(path)?;
    Ok(actual == expected)
}

/// Group identical files by exact content using a fast size pre-filter
/// followed by streaming SHA-256 hashing. Never deletes any file.
pub fn find_duplicates(paths: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let mut by_size: HashMap<u64, Vec<&PathBuf>> = HashMap::new();
    for p in paths {
        if let Ok(meta) = std::fs::metadata(p) {
            if meta.is_file() {
                by_size.entry(meta.len()).or_default().push(p);
            }
        }
    }
    let mut groups = Vec::new();
    for candidates in by_size.into_values() {
        if candidates.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for p in candidates {
            if let Ok(h) = compute_sha256(p) {
                by_hash.entry(h).or_default().push(p.clone());
            }
        }
        for group in by_hash.into_values() {
            if group.len() >= 2 {
                groups.push(group);
            }
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn computes_and_verifies_sha256() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("hello.txt");
        std::fs::write(&file, b"hello").unwrap();
        let hash = compute_sha256(&file).unwrap();
        assert_eq!(
            hash,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert!(verify_sha256(
            &file,
            "2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824"
        )
        .unwrap());
        assert!(!verify_sha256(
            &file,
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .unwrap());
        assert!(!verify_sha256(&file, "not-a-hash").unwrap());
    }

    #[test]
    fn finds_duplicate_groups_by_content() {
        let dir = TempDir::new().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let c = dir.path().join("c.bin");
        let d = dir.path().join("d.bin");
        std::fs::write(&a, b"same-content").unwrap();
        std::fs::write(&b, b"same-content").unwrap();
        std::fs::write(&c, b"diff-content").unwrap(); // same length, different bytes
        std::fs::write(&d, b"tiny").unwrap();
        let groups = find_duplicates(&[a.clone(), b.clone(), c, d]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);
    }
}
