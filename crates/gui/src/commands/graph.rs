use cc_core::{ir::CrateGraph, validate::validate};
use tauri::State;

use crate::state::AppState;

/// Parses a JSON string into a CrateGraph and stores it in AppState.
/// Returns the parsed graph or a list of parse errors.
#[tauri::command]
pub fn parse_json(
    json: String,
    state: State<AppState>,
) -> Result<CrateGraph, Vec<String>> {
    let value: serde_json::Value =
        serde_json::from_str(&json).map_err(|e| vec![e.to_string()])?;

    let graph = parser_json::parse(&value, "/tmp").map_err(|errs| {
        errs.into_iter().map(|e| e.to_string()).collect::<Vec<_>>()
    })?;

    *state.graph.lock().unwrap() = Some(graph.clone());
    Ok(graph)
}

/// Exports the current CrateGraph as formatted JSON.
#[tauri::command]
pub fn export_json(state: State<AppState>) -> Result<String, String> {
    let lock = state.graph.lock().unwrap();
    let graph = lock.as_ref().ok_or("No graph loaded")?;
    serde_json::to_string_pretty(graph).map_err(|e| e.to_string())
}

/// Validates the current CrateGraph.
/// Returns Ok(()) or the list of validation error messages.
#[tauri::command]
pub fn validate_graph(state: State<AppState>) -> Result<(), Vec<String>> {
    let lock = state.graph.lock().unwrap();
    let graph = lock.as_ref().ok_or_else(|| vec!["No graph loaded".to_string()])?;
    match validate(graph) {
        Ok(()) => Ok(()),
        Err(cc_core::error::CoreError::Validation(errs)) => {
            Err(errs.into_iter().map(|e| e.to_string()).collect())
        }
        Err(e) => Err(vec![e.to_string()]),
    }
}

/// Receives a CrateGraph from the frontend and updates AppState.
#[tauri::command]
pub fn sync_graph(graph: CrateGraph, state: State<AppState>) -> Result<(), String> {
    *state.graph.lock().unwrap() = Some(graph);
    Ok(())
}
