use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use crate::generate::tools::{create_file, create_folder};

#[derive(Debug, Clone)]
struct FunctionApi {
    name: String,
    signature: String,
    visibility: String,
    is_async: bool,
    file: String,
    line: usize,
}

pub fn generate_documentation(crate_name: &str, path: &str) -> Result<(), String> {
    let src_path = Path::new(path).join("src");
    let doc_path = Path::new(path).join("doc");

    create_folder(doc_path.to_string_lossy().as_ref())?;

    let mut rust_files = Vec::new();
    collect_rust_files(&src_path, &mut rust_files)?;
    rust_files.sort();

    let mut functions = Vec::new();
    for file in &rust_files {
        let content = fs::read_to_string(file)
            .map_err(|e| format!("Error reading source file '{}': {}", file.display(), e))?;

        let relative = file
            .strip_prefix(path)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");

        functions.extend(extract_functions(&content, &relative));
    }

    let readme = readme_content(crate_name);
    let agents = agents_content(crate_name);
    let api = api_content(crate_name, &functions);

    create_file(&format!("{}/README.md", path), &readme)?;
    create_file(&format!("{}/AGENTS.md", path), &agents)?;
    create_file(&format!("{}/doc/API.md", path), &api)?;

    Ok(())
}

fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Error reading directory '{}': {}", dir.display(), e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Error reading directory entry: {}", e))?;
        let entry_path = entry.path();

        if entry_path.is_dir() {
            collect_rust_files(&entry_path, files)?;
            continue;
        }

        if entry_path.extension() == Some(OsStr::new("rs")) {
            files.push(entry_path);
        }
    }

    Ok(())
}

fn extract_functions(content: &str, relative_file: &str) -> Vec<FunctionApi> {
    let mut functions = Vec::new();
    let mut lines = content.lines().enumerate();

    while let Some((line_idx, line)) = lines.next() {
        let trimmed = line.trim_start();

        if !is_function_start(trimmed) {
            continue;
        }

        let mut signature_parts = vec![trimmed.to_string()];

        if !trimmed.contains('{') && !trimmed.ends_with(';') {
            for (_, next_line) in lines.by_ref() {
                let next_trimmed = next_line.trim();
                signature_parts.push(next_trimmed.to_string());

                if next_trimmed.contains('{') || next_trimmed.ends_with(';') {
                    break;
                }
            }
        }

        let signature = normalize_signature(&signature_parts.join(" "));
        if let Some(name) = extract_function_name(&signature) {
            functions.push(FunctionApi {
                name,
                visibility: detect_visibility(&signature),
                is_async: signature.contains("async fn"),
                signature,
                file: relative_file.to_string(),
                line: line_idx + 1,
            });
        }
    }

    functions
}

fn is_function_start(line: &str) -> bool {
    if line.starts_with("//") || line.starts_with("/*") || line.starts_with('*') {
        return false;
    }

    line.starts_with("fn ")
        || line.starts_with("pub fn ")
        || line.starts_with("async fn ")
        || line.starts_with("pub async fn ")
        || line.starts_with("pub(crate) fn ")
        || line.starts_with("pub(crate) async fn ")
        || line.starts_with("pub(super) fn ")
        || line.starts_with("pub(super) async fn ")
}

fn normalize_signature(signature: &str) -> String {
    signature
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .replace(" {", "")
}

fn detect_visibility(signature: &str) -> String {
    if signature.starts_with("pub(crate)") {
        "pub(crate)".to_string()
    } else if signature.starts_with("pub(super)") {
        "pub(super)".to_string()
    } else if signature.starts_with("pub ") {
        "pub".to_string()
    } else {
        "private".to_string()
    }
}

fn extract_function_name(signature: &str) -> Option<String> {
    let fn_start = signature.find("fn ")? + 3;
    let rest = &signature[fn_start..];

    let mut name = String::new();
    for c in rest.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            name.push(c);
        } else {
            break;
        }
    }

    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn readme_content(crate_name: &str) -> String {
    format!(
        "# {}\n\nGenerated crate scaffold with domain/application/infrastructure/adapters layers.\n\n## Documentation\n\n- API catalog: [doc/API.md](./doc/API.md)\n- AI working guide: [AGENTS.md](./AGENTS.md)\n\n## Purpose\n\nThis crate is generated to accelerate clean architecture setup and keep boundaries explicit.\n\n## Development\n\n- Build: `cargo build`\n- Test: `cargo test`\n- Run: `cargo run`\n",
        crate_name
    )
}

fn agents_content(crate_name: &str) -> String {
    format!(
        "# AGENTS Guide - {}\n\nThis file is optimized for AI agents and contributors.\n\n## Goals\n\n- Keep generated architecture layers consistent.\n- Preserve clear domain boundaries.\n- Update docs whenever public APIs change.\n\n## Documentation Sources\n\n- API catalog: [doc/API.md](./doc/API.md)\n- Human overview: [README.md](./README.md)\n\n## Architecture Map\n\n- `src/domains`: business models and rules\n- `src/applications`: use-cases and orchestration\n- `src/infrastructures`: external data providers and storage\n- `src/adapters`: input/output adapters (e.g. HTTP)\n\n## AI-Friendly Contribution Rules\n\n- Prefer small, explicit functions over monolithic logic.\n- Keep naming aligned with domain vocabulary.\n- Preserve module boundaries (domain should not depend on adapters).\n- When adding/editing a function, sync `doc/API.md`.\n\n## Change Checklist\n\n- `cargo fmt`\n- `cargo clippy`\n- `cargo test`\n- Update docs links and API catalog when signatures change\n",
        crate_name
    )
}

fn api_content(crate_name: &str, functions: &[FunctionApi]) -> String {
    let mut sorted = functions.to_vec();
    sorted.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.line.cmp(&b.line))
            .then(a.name.cmp(&b.name))
    });

    let mut content = format!(
        "# API Catalog - {}\n\nAuto-generated function index designed for AI parsing and quick navigation.\n\n## Summary\n\n- total_functions: {}\n\n## Functions\n\n",
        crate_name,
        sorted.len()
    );

    for function in sorted {
        content.push_str(&format!(
            "### {}\n\n```yaml\nid: {}::{}:{}\nfile: {}\nline: {}\nvisibility: {}\nis_async: {}\n```\n\n```rust\n{}\n```\n\n",
            function.name,
            function.file,
            function.name,
            function.line,
            function.file,
            function.line,
            function.visibility,
            if function.is_async { "true" } else { "false" },
            function.signature
        ));
    }

    content
}
