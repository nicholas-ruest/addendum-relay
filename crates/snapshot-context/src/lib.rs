//! Versioned deterministic snapshot import/export.
use contract_model::Workspace;
use thiserror::Error;
/// Snapshot rejection.
#[derive(Debug, Error)]
pub enum SnapshotError {
    /// Invalid JSON.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// Invalid workspace.
    #[error(transparent)]
    Workspace(#[from] portfolio_context::PortfolioError),
}
/// Export accepted state.
pub fn export(value: &Workspace) -> Result<String, SnapshotError> {
    portfolio_context::validate(value)?;
    Ok(serde_json::to_string(value)?)
}
/// Parse and validate before a caller replaces accepted state.
pub fn import(text: &str) -> Result<Workspace, SnapshotError> {
    let value: Workspace = serde_json::from_str(text)?;
    portfolio_context::validate(&value)?;
    Ok(value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_import_is_rejected() {
        assert!(import("{").is_err())
    }
}
