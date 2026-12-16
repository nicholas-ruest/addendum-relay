//! Deterministic decision receipts.
use serde::Serialize;
use sha2::{Digest, Sha256};
/// Hash canonical JSON into a short display receipt.
pub fn mint<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let bytes = serde_json::to_vec(value)?;
    let full = format!("{:x}", Sha256::digest(bytes));
    Ok(full[..16].to_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts_are_deterministic() {
        assert_eq!(mint(&vec![1, 2]).unwrap(), mint(&vec![1, 2]).unwrap())
    }
}
