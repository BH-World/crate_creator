pub mod execute_logic;
pub mod trait_decl;
pub mod use_case;
pub(super) mod use_case_helpers;

use crate::{
    error::CoreError,
    generate::{
        context::GenerateContext,
        writer::{ensure_dir, render_module_exports, write_file},
    },
    ir::{ApplicationUseCase, CrateApplication},
};
use heck::ToSnakeCase;
use use_case::render_use_case_file;

fn application_path(path: &str) -> String {
    format!("{}/src/applications", path)
}
fn application_file_path(path: &str) -> String {
    format!("{}/src/applications.rs", path)
}

fn generate_use_case_file(
    path: &str,
    uc: &ApplicationUseCase,
    ctx: &GenerateContext,
    modules: &mut Vec<String>,
) -> Result<(), CoreError> {
    let module_name = uc.name.to_snake_case();
    let file_path = format!("{}/src/applications/{}.rs", path, module_name);
    modules.push(module_name);
    write_file(&file_path, &render_use_case_file(uc, ctx)?)?;
    Ok(())
}

/// Generates all use case files and the applications module index.
pub fn generate_applications(
    path: &str,
    applications: Vec<CrateApplication>,
    ctx: &GenerateContext,
) -> Result<(), CoreError> {
    let mut modules = Vec::new();
    ensure_dir(&application_path(path))?;

    for app in &applications {
        for uc in &app.use_cases {
            generate_use_case_file(path, uc, ctx, &mut modules)?;
        }
    }

    write_file(
        &application_file_path(path),
        &render_module_exports(&modules),
    )?;
    Ok(())
}
