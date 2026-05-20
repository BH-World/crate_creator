use heck::{ToSnakeCase, ToTitleCase};
use std::collections::{HashMap, HashSet};

use crate::{
    generate::{
        rust_file::{RustPresenterFileContent, RustRouteFileContent},
        tools::{create_file, create_folder, render_module_exports},
    },
    parse::{
        adapters::{AdapterType, CrateAdapter, HttpAdapterConfig, HttpRoute, HttpRouteNeed, UseCaseCall},
        applications::{ApplicationNeeds, ApplicationUseCase, CrateApplication, IOKind},
    },
};

fn io_kind_to_string(kind: &IOKind) -> String {
    match kind {
        IOKind::Value(t) => t.clone(),
        IOKind::Option(t) => format!("Option<{}>", t),
    }
}

fn find_use_case<'a>(applications: &'a [CrateApplication], name: &str) -> Option<&'a ApplicationUseCase> {
    applications
        .iter()
        .flat_map(|application| application.use_cases.iter())
        .find(|use_case| use_case.name == name)
}

fn adapter_file_path(path: &str) -> String {
    format!("{path}/src/adapters.rs")
}

fn http_folder_path(path: &str) -> String {
    format!("{path}/src/adapters/http")
}

fn http_file_path(path: &str) -> String {
    format!("{path}/src/adapters/http.rs")
}

fn http_presenter_file_path(path: &str) -> String {
    format!("{path}/src/adapters/http/presenter.rs")
}

fn find_params(route: &HttpRoute) -> HashMap<String, String> {
    let mut params = HashMap::new();

    for segment in route.path.split('/') {
        if segment.starts_with('{') && segment.ends_with('}') {
            let inner = &segment[1..segment.len() - 1];

            let (name, type_str) = match inner.split_once(':') {
                Some((n, t)) => (n.to_string(), t.to_string()),
                None => (inner.to_string(), "String".to_string()),
            };

            params.insert(format!("Path({})", name), format!("Path<{}>", type_str));
        }
    }
    params
}

fn route_param_type_imports(route: &HttpRoute) -> HashSet<String> {
    let mut imports = HashSet::new();

    for segment in route.path.split('/') {
        if segment.starts_with('{') && segment.ends_with('}') {
            let inner = &segment[1..segment.len() - 1];

            if let Some((_, type_str)) = inner.split_once(':') {
                match type_str {
                    "EntityId" => {
                        imports.insert("use common::EntityId;".to_string());
                    }
                    "UserId" => {
                        imports.insert("use user::UserId;".to_string());
                    }
                    _ => {}
                }
            }
        }
    }

    imports
}

fn route_path_param_types(route: &HttpRoute) -> HashMap<String, String> {
    let mut params = HashMap::new();

    for segment in route.path.split('/') {
        if segment.starts_with('{') && segment.ends_with('}') {
            let inner = &segment[1..segment.len() - 1];

            let (name, type_str) = match inner.split_once(':') {
                Some((n, t)) => (n.to_string(), t.to_string()),
                None => (inner.to_string(), "String".to_string()),
            };

            params.insert(name, type_str);
        }
    }

    params
}

fn route_use_case_input_types(
    route: &HttpRoute,
    use_case_call: &UseCaseCall,
    application_use_case: &ApplicationUseCase,
) -> HashMap<String, String> {
    let mut input_types = HashMap::new();
    let path_param_types = route_path_param_types(route);

    for param_name in &use_case_call.params {
        if let Some(param_type) = path_param_types.get(param_name) {
            input_types.insert(param_name.clone(), param_type.clone());
        } else if let Some(body_type) = use_case_call.body.get(param_name) {
            input_types.insert(param_name.clone(), body_type.clone());
        } else if let Some(kind) = application_use_case.inputs.get(param_name) {
            input_types.insert(param_name.clone(), io_kind_to_string(kind));
        }
    }

    for (field_name, field_type) in &use_case_call.body {
        input_types.entry(field_name.clone()).or_insert(field_type.clone());
    }

    for (field_name, kind) in &application_use_case.inputs {
        let type_name = io_kind_to_string(kind);
        if field_name == "user_id" || type_name == "UserId" {
            input_types.insert(field_name.clone(), type_name);
        } else if let Some(param_type) = path_param_types.get(field_name) {
            input_types.insert(field_name.clone(), param_type.clone());
        } else if let Some(body_type) = use_case_call.body.get(field_name) {
            input_types.insert(field_name.clone(), body_type.clone());
        } else {
            input_types.insert(field_name.clone(), type_name);
        }
    }

    input_types
}

fn generate_route(
    path: &str,
    route: &HttpRoute,
    applications: &[CrateApplication],
    generated_routes: &mut Vec<String>,
    http_presenter_code_config: &RustPresenterFileContent,
    route_headers: &str,
) -> Result<(), String> {
    let file = format!("{}.rs", route.name);
    let path = format!("{}/src/adapters/http/{}", path, file);
    let mut file_content_config = RustRouteFileContent::from(http_presenter_code_config);

    // Build per-route headers: start from shared route headers but only
    // append the type imports that are actually used by this route to avoid
    // unused-import warnings in other route files.
    let mut local_headers = route_headers.to_string();
    let route_type_imports = route_param_type_imports(route);
    for imp in route_type_imports {
        if !local_headers.contains(&imp) {
            local_headers.push_str(&format!("{}\n", imp));
        }
    }

    file_content_config.headers = format!(
        "{}use crate::adapters::http::presenter::{};\n",
        local_headers,
        http_presenter_code_config.struct_name
    );

    file_content_config.function_name = route.name.clone();
    file_content_config.params = find_params(route);

    for need in &route.needs {
        if let HttpRouteNeed::UseCase(use_case) = need {
            let application_use_case = find_use_case(applications, &use_case.name)
                .ok_or_else(|| format!("HTTP route references unknown use case '{}'", use_case.name))?;

            file_content_config.use_case_name = use_case.name.clone();
            file_content_config.use_case_attr = use_case.name.to_snake_case();
            file_content_config.use_case_params = use_case.params.clone();
            file_content_config.use_case_input_types = route_use_case_input_types(route, use_case, application_use_case);
            file_content_config.use_case_error_type = format!("{}Error", use_case.name);
            file_content_config.error_mapping = use_case.error_mapping.clone();

            // Compute final error variants similar to application generation logic

            let mut error_variants = application_use_case.errors.clone();
            let has_id_input = application_use_case.inputs.contains_key("id") || use_case.params.iter().any(|p| p == "id");

            let needs_forbidden = application_use_case
                .needs
                .iter()
                .any(|n| matches!(n, ApplicationNeeds::Permission(_)));

            let mut needs_not_found = false;
            for need in &application_use_case.needs {
                if let ApplicationNeeds::Permission(up) = need {
                    if up.action == "read" || up.action == "update" {
                        needs_not_found = true;
                        break;
                    }
                }
            }

            if needs_forbidden && !error_variants.iter().any(|e| e.starts_with("Forbidden")) {
                error_variants.insert(0, "Forbidden".to_string());
            }

            if needs_not_found && has_id_input && !error_variants.iter().any(|e| e.starts_with("NotFound")) {
                error_variants.insert(0, "NotFound".to_string());
            }

            if !error_variants.iter().any(|e| e.starts_with("Unknown")) {
                error_variants.push("Unknown(String)".to_string());
            }

            file_content_config.error_variants = error_variants;
            if !file_content_config.params.is_empty() {
                file_content_config.headers.push_str("use axum::extract::Path;\n");
            }
            break;
        }
    }

    generated_routes.push(route.name.to_snake_case());

    create_file(&path, &file_content_config.to_string())
}

fn get_http_presenter_code_config(name: &str, config: &HttpAdapterConfig) -> Result<RustPresenterFileContent, String> {
    let mut rust_file_content = RustPresenterFileContent::new();
    let mut axum_imports_methods: HashSet<String> = HashSet::new();
    let mut use_case_imports: HashSet<String> = HashSet::new();

    // Allow-list for generated adapter files to avoid spurious warnings
    // from edge-cases in generation (imports, unreachable patterns, unused vars).
    rust_file_content
        .headers
        .push_str("#![allow(unused_imports, unreachable_patterns, unused_variables)]\n");
    rust_file_content.headers.push_str("use auth::UserContext;\n");
    // `UseCase` is only needed in presenter implementations; avoid leaking it
    // into route files to prevent unused-import warnings.
    rust_file_content.headers.push_str("use common::HttpResult;\n");
    rust_file_content.headers.push_str("use common::HttpError;\n");
    rust_file_content.headers.push_str("use axum::http::StatusCode;\n");
    rust_file_content.headers.push_str("use std::sync::Arc;\n");
    rust_file_content.headers.push_str("use axum::{extract::State, Json};\n");
    rust_file_content.presenter_headers.push_str("use common::HttpPresenter;\n");
    rust_file_content.presenter_headers.push_str("use std::sync::Arc;\n");
    rust_file_content.struct_name = format!("{}HttpPresenter", name.to_title_case().replace(' ', ""));

    for route in &config.routes {
        for need in &route.needs {
            if let HttpRouteNeed::UseCase(use_case) = need {
                let use_case_trait_name = use_case.name.clone();
                let use_case_trait_type =
                    format!("{}UseCaseTrait + Send + Sync + 'static", use_case.name);
                let use_case_module_name = use_case.name.to_snake_case();

                rust_file_content
                    .templates
                    .insert(use_case_trait_name.clone(), use_case_trait_type);
                rust_file_content
                    .attributes
                    .insert(use_case_module_name.clone(), use_case_trait_name);
                use_case_imports.insert(use_case_module_name);
            }
        }

        rust_file_content.routes.insert(
            (route.path.clone(), route.method.clone()),
            format!(
                "{}(Self::{})",
                route.method.to_string().to_lowercase(),
                route.name.to_snake_case()
            ),
        );
        axum_imports_methods.insert(route.method.to_string().to_lowercase());
    }

    rust_file_content.presenter_headers.push_str(&format!(
        "use axum::{{Router, routing::{{{}}}}};\n",
        axum_imports_methods
            .into_iter()
            .collect::<Vec<String>>()
            .join(", ")
    ));

    let mut use_case_imports = use_case_imports.into_iter().collect::<Vec<String>>();
    use_case_imports.sort();
    for use_case_import in use_case_imports {
        rust_file_content
            .headers
            .push_str(&format!("use crate::applications::{}::*;\n", use_case_import));
        rust_file_content
            .presenter_headers
            .push_str(&format!("use crate::applications::{}::*;\n", use_case_import));
    }

    Ok(rust_file_content)
}

fn generate_http_adapter(
    name: &str,
    path: &str,
    config: &HttpAdapterConfig,
    applications: &[CrateApplication],
) -> Result<(), String> {
    create_folder(&http_folder_path(path))?;
    let presenter_config = get_http_presenter_code_config(name, config)?;
    let mut generated_modules = vec!["presenter".to_string()];
    let mut use_case_imports = HashSet::new();

    for route in &config.routes {
        for need in &route.needs {
            if let HttpRouteNeed::UseCase(use_case) = need {
                use_case_imports.insert(use_case.name.to_snake_case());
            }
        }
    }

    let mut use_case_imports = use_case_imports.into_iter().collect::<Vec<String>>();
    use_case_imports.sort();
    let mut route_headers = presenter_config.headers.clone();

    let mut route_type_imports = HashSet::new();

    for route in &config.routes {
        route_type_imports.extend(route_param_type_imports(route));
    }

    let mut route_type_imports = route_type_imports.into_iter().collect::<Vec<String>>();
    route_type_imports.sort();

    for type_import in route_type_imports {
        if !route_headers.contains(&type_import) {
            route_headers.push_str(&format!("{}\n", type_import));
        }
    }

    for use_case_import in use_case_imports {
        let use_case_import_line = format!("use crate::applications::{}::*;\n", use_case_import);
        if !route_headers.contains(&use_case_import_line) {
            route_headers.push_str(&use_case_import_line);
        }
    }

    for route in &config.routes {
        generate_route(path, route, applications, &mut generated_modules, &presenter_config, &route_headers)?;
    }

    // For the `adapters/http` module we only declare `pub mod` entries —
    // avoid re-exporting with `pub use` to prevent unused-glob-import warnings
    // inside the generated crate while keeping the modules available.
    let http_mods = generated_modules
        .iter()
        .map(|m| format!("pub mod {};", m))
        .collect::<Vec<String>>()
        .join("\n");
    create_file(&http_file_path(path), &format!("{}\n", http_mods))?;
    create_file(&http_presenter_file_path(path), &presenter_config.to_string())
}

fn generate_adapter(
    name: &str,
    path: &str,
    adapter: &CrateAdapter,
    applications: &[CrateApplication],
    modules: &mut Vec<String>,
) -> Result<(), String> {
    match &adapter.adapter_type {
        AdapterType::Http(config) => {
            generate_http_adapter(name, path, config, applications)?;
            modules.push("http".to_string());
            Ok(())
        }
    }
}

pub fn generate_adapters(
    name: &str,
    path: &str,
    graph: Vec<CrateAdapter>,
    applications: &[CrateApplication],
) -> Result<(), String> {
    let mut adapter_modules = Vec::new();
    graph
        .iter()
        .try_for_each(|x| generate_adapter(name, path, x, applications, &mut adapter_modules))?;

    create_file(&adapter_file_path(path), &render_module_exports(&adapter_modules))?;
    Ok(())
}
