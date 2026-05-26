use crate::error::GenerateError;
use std::process::Command;

/// Writes `content` to `path`, deduplicating import-like lines.
pub fn write_file(path: &str, content: &str) -> Result<(), GenerateError> {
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
    // Log write for debugging persistence/trait generation
    println!("[core::generate] Writing file: {} ({} bytes)", path, final_content.len());
    std::fs::write(path, final_content).map_err(|source| GenerateError::Io {
        path: path.to_string(),
        source,
    })
}

/// Creates all parent directories for `path`.
pub fn ensure_dir(path: &str) -> Result<(), GenerateError> {
    std::fs::create_dir_all(path).map_err(|source| GenerateError::Io {
        path: path.to_string(),
        source,
    })
}

/// Replaces all `(token, value)` pairs in `template` and returns the result.
pub fn apply_template(template: &str, replacements: &[(&str, &str)]) -> String {
    let mut rendered = template.to_string();
    for (token, value) in replacements {
        rendered = rendered.replace(token, value);
    }
    rendered
}

/// Renders `pub mod` and `pub use` declarations for each module name.
pub fn render_module_exports(modules: &[String]) -> String {
    let mut unique = modules.to_vec();
    unique.sort();
    unique.dedup();

    if unique.is_empty() {
        return String::new();
    }

    format!(
        "{}\n\n{}\n",
        unique
            .iter()
            .map(|m| format!("pub mod {};", m))
            .collect::<Vec<_>>()
            .join("\n"),
        unique
            .iter()
            .map(|m| format!("pub use {}::*;", m))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Runs `cargo fmt` on the generated crate at `crate_path`.
pub fn format_crate(crate_path: &str) -> Result<(), GenerateError> {
    println!("Formatting generated crate with cargo fmt...");
    let cargo_toml = format!("{}/Cargo.toml", crate_path);

    let output = Command::new("cargo")
        .arg("fmt")
        .arg("--manifest-path")
        .arg(&cargo_toml)
        .output()
        .map_err(|source| GenerateError::Io {
            path: cargo_toml.clone(),
            source,
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(GenerateError::Format(stderr));
    }

    println!("Formatting completed successfully");
    Ok(())
}
