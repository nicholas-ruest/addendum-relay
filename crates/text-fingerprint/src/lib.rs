//! Stable bounded text normalization and fingerprinting.
use sha2::{Digest, Sha256};
/// Normalize whitespace before identity hashing.
#[must_use]
pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Compute the full SHA-256 identity of normalized text.
#[must_use]
pub fn fingerprint(text: &str) -> String {
    format!("{:x}", Sha256::digest(normalize(text).as_bytes()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whitespace_does_not_change_identity() {
        assert_eq!(fingerprint("a  b"), fingerprint("a\nb"))
    }
}
