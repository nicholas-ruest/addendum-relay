//! Browser boundary for the Rust application.
use contract_model::Workspace;
use wasm_bindgen::prelude::*;

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

/// Return the authored demonstration workspace.
#[wasm_bindgen]
pub fn seed_workspace() -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(&application::seed_workspace()).map_err(js_error)
}

/// Analyze a workspace using Rust-owned domain and frontier logic.
#[wasm_bindgen]
pub fn analyze_workspace(value: JsValue) -> Result<JsValue, JsValue> {
    let workspace: Workspace = serde_wasm_bindgen::from_value(value).map_err(js_error)?;
    let analysis = application::analyze(&workspace).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&analysis).map_err(js_error)
}

/// Return the Rust-owned graph projection for Apache ECharts.
#[wasm_bindgen]
pub fn graph_for(value: JsValue) -> Result<JsValue, JsValue> {
    let workspace: Workspace = serde_wasm_bindgen::from_value(value).map_err(js_error)?;
    let analysis = application::analyze(&workspace).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&application::graph(&analysis)).map_err(js_error)
}

/// Accept bounded Mozilla Readability output.
#[wasm_bindgen]
pub fn accept_extracted(text: &str, source: &str, observed_at: &str) -> Result<JsValue, JsValue> {
    let changes = application::accept_extracted(text, source, observed_at).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&changes).map_err(js_error)
}

/// Atomically accept Readability output into Rust-owned workspace state.
#[wasm_bindgen]
pub fn accept_import(
    value: JsValue,
    text: &str,
    source: &str,
    observed_at: &str,
) -> Result<JsValue, JsValue> {
    let workspace: Workspace = serde_wasm_bindgen::from_value(value).map_err(js_error)?;
    let next =
        application::accept_import(&workspace, text, source, observed_at).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&next).map_err(js_error)
}

/// Revise one answer through the Rust aggregate.
#[wasm_bindgen]
pub fn revise_answer(value: JsValue, answer_id: &str, text: &str) -> Result<JsValue, JsValue> {
    let workspace: Workspace = serde_wasm_bindgen::from_value(value).map_err(js_error)?;
    let next = application::revise(&workspace, answer_id, text).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&next).map_err(js_error)
}

/// Validate imported snapshot JSON before state replacement.
#[wasm_bindgen]
pub fn import_snapshot(text: &str) -> Result<JsValue, JsValue> {
    let workspace = application::import_snapshot(text).map_err(js_error)?;
    serde_wasm_bindgen::to_value(&workspace).map_err(js_error)
}

/// Export a validated workspace snapshot.
#[wasm_bindgen]
pub fn export_snapshot(value: JsValue) -> Result<String, JsValue> {
    let workspace: Workspace = serde_wasm_bindgen::from_value(value).map_err(js_error)?;
    application::export_snapshot(&workspace).map_err(js_error)
}

#[cfg(test)]
mod tests {
    #[test]
    fn browser_boundary_exports_all_commands() {
        let source = include_str!("lib.rs");
        for command in [
            "seed_workspace",
            "analyze_workspace",
            "graph_for",
            "accept_extracted",
            "accept_import",
            "revise_answer",
            "import_snapshot",
            "export_snapshot",
        ] {
            assert!(
                source.contains(&format!("pub fn {command}")),
                "missing browser command: {command}"
            );
        }
    }
}
