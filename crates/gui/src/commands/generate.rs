use cc_core::generate::generate_crate;
use cc_core::generate::context::LogicGenerator;
use tauri::State;

use crate::state::AppState;

#[derive(serde::Serialize)]
pub struct GenerateSummary {
    pub files_created: u32,
    pub output_path: String,
    pub warnings: Vec<String>,
}

/// Generates the crate into `output` directory.
#[tauri::command]
pub async fn generate_crate_cmd(
    output: String,
    ai_enabled: bool,
    state: State<'_, AppState>,
) -> Result<GenerateSummary, String> {
    let mut graph = {
        let lock = state.graph.lock().unwrap();
        lock.as_ref().ok_or("No graph loaded")?.clone()
    };

    graph.path = format!("{}/{}", output.trim_end_matches('/'), graph.name);
    let output_path = graph.path.clone();

    let mut warnings: Vec<String> = Vec::new();

    let ai_client = if ai_enabled {
        match ai::ai_client_from_env() {
            Ok(c) => Some(c),
            Err(e) => {
                warnings.push(format!("AI unavailable: {e}, falling back to defaults"));
                None
            }
        }
    } else {
        None
    };

    let logic_gen: Option<&dyn LogicGenerator> =
        ai_client.as_ref().map(|c| c as &dyn LogicGenerator);

    generate_crate(&graph, &output, logic_gen).map_err(|e| e.to_string())?;

    let files_created = count_files_recursive(&output_path);

    Ok(GenerateSummary {
        files_created,
        output_path,
        warnings,
    })
}

/// Opens a native folder-picker dialog. Returns the chosen path or None if cancelled.
#[tauri::command]
pub async fn pick_output_dir(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    rx.await
        .ok()
        .flatten()
        .map(|p| p.to_string())
}

fn count_files_recursive(dir: &str) -> u32 {
    fn walk(path: &std::path::Path) -> u32 {
        let Ok(entries) = std::fs::read_dir(path) else { return 0 };
        entries
            .filter_map(|e| e.ok())
            .map(|e| {
                let ft = e.file_type().ok();
                if ft.map(|t| t.is_dir()).unwrap_or(false) {
                    walk(&e.path())
                } else {
                    1
                }
            })
            .sum()
    }
    walk(std::path::Path::new(dir))
}
