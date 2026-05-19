pub fn create_folder(path: &str) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| format!("Error creating folder: {}", e))
}

pub fn create_file(path: &str, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("Error creating file: {}", e))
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
