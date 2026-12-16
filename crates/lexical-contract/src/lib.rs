//! Stable block identity boundary for Meta Lexical editor state.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;
/// Addressable answer block.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Block {
    /// Stable block id.
    pub id: String,
    /// Plain text mirrored into Rust.
    pub text: String,
}
/// Editor contract error.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum BlockError {
    /// Duplicate, empty, or oversized block.
    #[error("editor blocks require unique ids and bounded text")]
    Invalid,
}
/// Validate imported Lexical block mirrors.
pub fn validate(blocks: &[Block]) -> Result<(), BlockError> {
    let mut ids = HashSet::new();
    if blocks
        .iter()
        .any(|b| b.id.trim().is_empty() || !ids.insert(&b.id) || b.text.len() > 50_000)
    {
        Err(BlockError::Invalid)
    } else {
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_block_ids_fail() {
        let b = Block {
            id: "b1".into(),
            text: "x".into(),
        };
        assert!(validate(&[b.clone(), b]).is_err())
    }
}
