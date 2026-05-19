use crate::generate::tools::{create_file, render_module_exports};

fn lib_rs_file_path(path: &str) -> String {
    format!("{}/src/lib.rs", path)
}

fn lib_rs_content() -> String {
    render_module_exports(&vec![
        "adapters".to_string(),
        "applications".to_string(),
        "domains".to_string(),
        "infrastructures".to_string(),
    ])
}

pub fn generate_lib_rs(path: &str) -> Result<(), String> {
    create_file(&lib_rs_file_path(path), &lib_rs_content())
}
