//! Anti-corruption boundary for Mozilla Readability output.
use thiserror::Error;
/// Extraction rejection.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum ExtractionError {
    /// Missing, script-bearing, or oversized extracted text.
    #[error("extracted document is empty, unsafe, or oversized")]
    Invalid,
}
/// Validate text after browser-side Readability extraction.
pub fn accept_readability_text(text: &str) -> Result<String, ExtractionError> {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    if trimmed.len() < 24
        || trimmed.len() > 200_000
        || lower.contains("<script")
        || lower.contains("javascript:")
    {
        return Err(ExtractionError::Invalid);
    }
    Ok(trimmed.into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_payload_is_rejected() {
        assert!(accept_readability_text("<script>alert(1)</script> enough text here").is_err())
    }
}
