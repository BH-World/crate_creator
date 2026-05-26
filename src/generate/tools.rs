pub fn create_folder(path: &str) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| format!("Error creating folder: {}", e))
}

pub fn create_file(path: &str, content: &str) -> Result<(), String> {
    // Deduplicate only import-like and module-export lines (e.g. `use ...`,
    // `pub use ...`, and crate-level `#![...]` attributes). This avoids
    // removing repeated structural lines like `}` while still preventing
    // duplicated imports caused by generation logic.
    let mut seen_imports = std::collections::HashSet::new();
    let mut out_lines = Vec::new();
    for line in content.lines() {
        let key = line.trim_end().to_string();
        let is_import_like = key.starts_with("use ")
            || key.starts_with("pub use ")
            || key.starts_with("#![")
            || key.starts_with("use crate::");

        if is_import_like {
            if seen_imports.contains(&key) {
                continue;
            }
            seen_imports.insert(key.clone());
        }
        out_lines.push(line);
    }

    let final_content = out_lines.join("\n");
    // Log file creation for traceability
    println!("[generator] Creating file: {} ({} bytes)", path, final_content.len());
    std::fs::write(path, final_content).map_err(|e| format!("Error creating file: {}", e))
}

pub fn apply_template(template: &str, replacements: &[(&str, &str)]) -> String {
    let mut rendered = template.to_string();

    for (token, value) in replacements {
        rendered = rendered.replace(token, value);
    }

    rendered
}

pub fn render_module_exports(modules: &[String]) -> String {
    let mut unique_modules = modules.to_vec();
    unique_modules.sort();
    unique_modules.dedup();

    if unique_modules.is_empty() {
        return String::new();
    }

    format!(
        "{}\n\n{}\n",
        unique_modules
            .iter()
            .map(|module_name| format!("pub mod {};", module_name))
            .collect::<Vec<String>>()
            .join("\n"),
        unique_modules
            .iter()
            .map(|module_name| format!("pub use {}::*;", module_name))
            .collect::<Vec<String>>()
            .join("\n")
    )
}

pub fn format_crate(crate_path: &str) -> Result<(), String> {
    use std::process::Command;

    println!("Formatting generated crate with cargo fmt...");
    
    let cargo_toml = format!("{}/Cargo.toml", crate_path);
    
    let output = Command::new("cargo")
        .arg("fmt")
        .arg("--manifest-path")
        .arg(&cargo_toml)
        .output()
        .map_err(|e| format!("Failed to run cargo fmt: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo fmt failed: {}", stderr));
    }

    println!("Formatting completed successfully");
    Ok(())
}
