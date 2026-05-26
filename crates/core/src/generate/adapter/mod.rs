pub mod http;

use crate::{
    error::CoreError,
    generate::writer::{render_module_exports, write_file},
    ir::{AdapterType, CrateAdapter, CrateApplication},
};
use http::generate_http_adapter;

fn adapter_file_path(path: &str) -> String {
    format!("{}/src/adapters.rs", path)
}

fn generate_adapter(
    name: &str,
    path: &str,
    adapter: &CrateAdapter,
    applications: &[CrateApplication],
    modules: &mut Vec<String>,
) -> Result<(), CoreError> {
    match &adapter.adapter_type {
        AdapterType::Http(config) => {
            generate_http_adapter(name, path, config, applications)?;
            modules.push("http".to_string());
        }
    }
    Ok(())
}

/// Generates all adapter layer files and the adapters module index.
pub fn generate_adapters(
    name: &str,
    path: &str,
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
) -> Result<(), CoreError> {
    let mut modules = Vec::new();
    for adapter in adapters {
        generate_adapter(name, path, adapter, applications, &mut modules)?;
    }
    write_file(&adapter_file_path(path), &render_module_exports(&modules))?;
    Ok(())
}
