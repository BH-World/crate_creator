pub mod psql;

use crate::{
    error::CoreError,
    generate::{
        context::CreatedDomains,
        writer::{ensure_dir, render_module_exports, write_file},
    },
    ir::{CrateInfrastructure, StorageKind},
};
use psql::generate_psql_storage;

fn infrastructures_folder_path(path: &str) -> String {
    format!("{}/src/infrastructures", path)
}
fn infrastructures_file_path(path: &str) -> String {
    format!("{}/src/infrastructures.rs", path)
}
fn storage_folder_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage", path)
}
fn storage_file_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage.rs", path)
}

fn generate_infrastructure(
    path: &str,
    infra: &CrateInfrastructure,
    created: &CreatedDomains,
    modules: &mut Vec<String>,
) -> Result<(), CoreError> {
    ensure_dir(&storage_folder_path(path))?;
    for storage in &infra.storages {
        match storage {
            StorageKind::Psql(psql) => {
                generate_psql_storage(path, psql, created)?;
                modules.push("storage".to_string());
            }
        }
    }
    write_file(
        &storage_file_path(path),
        "pub mod psql;\n\npub use psql::*;\n",
    )?;
    Ok(())
}

/// Generates all infrastructure layer files and the infrastructures module index.
pub fn generate_infrastructures(
    path: &str,
    infrastructures: &[CrateInfrastructure],
    created: &CreatedDomains,
) -> Result<(), CoreError> {
    ensure_dir(&infrastructures_folder_path(path))?;
    let mut modules = Vec::new();
    for infra in infrastructures {
        generate_infrastructure(path, infra, created, &mut modules)?;
    }
    write_file(
        &infrastructures_file_path(path),
        &render_module_exports(&modules),
    )?;
    Ok(())
}
