use heck::{ToSnakeCase, ToTitleCase};

use crate::parse::{
    adapters::{AdapterType, CrateAdapter},
    infrastructures::{CrateInfrastructure, StorageKind},
};

use super::tools::{create_file, create_folder};

fn main_rs_file_path(path: &str) -> String {
    format!("{}/src/main.rs", path)
}

fn infer_env_vars(adapters: &[CrateAdapter], infrastructures: &[CrateInfrastructure]) -> Vec<(&'static str, &'static str)> {
    let mut env_vars = Vec::new();

    let has_http_adapter = adapters
        .iter()
        .any(|adapter| matches!(adapter.adapter_type, AdapterType::Http(_)));
    if has_http_adapter {
        env_vars.push(("APP_HOST", "0.0.0.0"));
        env_vars.push(("APP_PORT", "3000"));
    }

    let has_psql_storage = infrastructures.iter().any(|infra| {
        infra
            .storages
            .iter()
            .any(|storage| matches!(storage, StorageKind::Psql(_)))
    });
    if has_psql_storage {
        env_vars.push((
            "DATABASE_URL",
            "postgres://postgres:postgres@localhost:5432/postgres",
        ));
    }

    env_vars
}

fn render_env_initializer(env_vars: &[(&str, &str)]) -> String {
    if env_vars.is_empty() {
        "fn init_env() -> std::collections::HashMap<&'static str, String> {\n    std::collections::HashMap::new()\n}\n"
            .to_string()
    } else {
        let initialized_values = env_vars
            .iter()
            .map(|(name, default)| {
                format!(
                    "    values.insert(\"{}\", std::env::var(\"{}\").unwrap_or_else(|_| \"{}\".to_string()));",
                    name, name, default
                )
            })
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            "fn init_env() -> std::collections::HashMap<&'static str, String> {{\n    let mut values = std::collections::HashMap::new();\n{}\n    values\n}}\n",
            initialized_values
        )
    }
}

fn main_rs_content(
    crate_name: &str,
    adapters: &[CrateAdapter],
    infrastructures: &[CrateInfrastructure],
) -> String {
    let env_vars = infer_env_vars(adapters, infrastructures);
    let init_env_fn = render_env_initializer(&env_vars);

    let has_http_adapter = adapters
        .iter()
        .any(|adapter| matches!(adapter.adapter_type, AdapterType::Http(_)));

    if has_http_adapter {
        let lib_name = crate_name.replace('-', "_").to_snake_case();
        let presenter_name = format!("{}HttpPresenter", crate_name.to_title_case());

        format!(
            "use std::sync::Arc;\n\nuse common::HttpPresenter;\n\nuse {}::adapters::{};\n\n{}\n#[tokio::main]\nasync fn main() -> Result<(), String> {{\n    dotenvy::dotenv().ok();\n    let env_values = init_env();\n\n    let host = env_values\n        .get(\"APP_HOST\")\n        .cloned()\n        .unwrap_or_else(|| \"0.0.0.0\".to_string());\n    let port = env_values\n        .get(\"APP_PORT\")\n        .cloned()\n        .unwrap_or_else(|| \"3000\".to_string());\n    let address = format!(\"{{}}:{{}}\", host, port);\n\n    let presenter = Arc::new({}::new());\n    let app = presenter.router();\n\n    let listener = tokio::net::TcpListener::bind(&address)\n        .await\n        .map_err(|e| format!(\"Failed to bind {{}}: {{}}\", address, e))?;\n\n    println!(\"HTTP server running on {{}}\", address);\n\n    axum::serve(listener, app)\n        .await\n        .map_err(|e| format!(\"HTTP server error: {{}}\", e))\n}}\n",
            lib_name, presenter_name, init_env_fn, presenter_name
        )
    } else {
        format!(
            "{}\nfn main() -> Result<(), String> {{\n    dotenvy::dotenv().ok();\n    let _ = init_env();\n    println!(\"No HTTP adapter configured; generated crate is initialized.\");\n    Ok(())\n}}\n",
            init_env_fn
        )
    }
}

pub fn generate_main_rs(
    crate_name: &str,
    path: &str,
    adapters: &[CrateAdapter],
    infrastructures: &[CrateInfrastructure],
) -> Result<(), String> {
    let src_path = format!("{}/src", path);
    create_folder(&src_path)?;
    create_file(
        &main_rs_file_path(path),
        &main_rs_content(crate_name, adapters, infrastructures),
    )
}
