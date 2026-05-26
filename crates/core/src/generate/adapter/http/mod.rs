pub mod presenter;
pub mod route;

use crate::{
    error::CoreError,
    generate::writer::{ensure_dir, write_file},
    ir::{CrateApplication, HttpAdapterConfig, HttpRouteNeed},
};
use heck::ToSnakeCase;
use presenter::build_presenter_config;
use route::generate_route;
use std::collections::HashSet;

fn http_folder_path(path: &str) -> String {
    format!("{}/src/adapters/http", path)
}
fn http_file_path(path: &str) -> String {
    format!("{}/src/adapters/http.rs", path)
}

/// Generates the HTTP adapter: presenter and all route handlers.
pub fn generate_http_adapter(
    name: &str,
    path: &str,
    config: &HttpAdapterConfig,
    applications: &[CrateApplication],
) -> Result<(), CoreError> {
    ensure_dir(&http_folder_path(path))?;
    let presenter_config = build_presenter_config(name, config)?;
    let mut generated_modules = vec!["presenter".to_string()];
    let mut route_headers = presenter_config.headers.clone();

    let mut uc_imports: HashSet<String> = HashSet::new();
    let mut type_imports: HashSet<String> = HashSet::new();

    for route in &config.routes {
        for need in &route.needs {
            if let HttpRouteNeed::UseCase(uc) = need {
                uc_imports.insert(uc.name.to_snake_case());
            }
        }
        type_imports.extend(route::route_param_type_imports(route));
    }

    let mut sorted_type: Vec<_> = type_imports.into_iter().collect();
    sorted_type.sort();
    for imp in sorted_type {
        if !route_headers.contains(&imp) {
            route_headers.push_str(&format!("{}\n", imp));
        }
    }

    let mut sorted_uc: Vec<_> = uc_imports.into_iter().collect();
    sorted_uc.sort();
    for uc in sorted_uc {
        let line = format!("use crate::applications::{}::*;\n", uc);
        if !route_headers.contains(&line) {
            route_headers.push_str(&line);
        }
    }

    for route in &config.routes {
        generate_route(
            path,
            route,
            applications,
            &mut generated_modules,
            &presenter_config,
            &route_headers,
        )?;
    }

    let http_mods = generated_modules
        .iter()
        .map(|m| format!("pub mod {};", m))
        .collect::<Vec<_>>()
        .join("\n");
    write_file(&http_file_path(path), &format!("{}\n", http_mods))?;

    let presenter_path = format!("{}/src/adapters/http/presenter.rs", path);
    let presenter_content = format!("{}", presenter_config);
    write_file(&presenter_path, &presenter_content)?;
    Ok(())
}
