use heck::{ToSnakeCase, ToTitleCase};
use std::collections::{HashMap, HashSet};

use crate::{
    generate::{
        rust_file::{RustPresenterFileContent, RustRouteFileContent},
        tools::{create_file, create_folder, render_module_exports},
    },
    parse::adapters::{AdapterType, CrateAdapter, HttpAdapterConfig, HttpRoute, HttpRouteNeed},
};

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

fn generate_route(
    path: &str,
    route: &HttpRoute,
    generated_routes: &mut Vec<String>,
    http_presenter_code_config: &RustPresenterFileContent,
) -> Result<(), String> {
    let file = format!("{}.rs", route.name);
    let path = format!("{}/src/adapters/http/{}", path, file);
    let mut file_content_config = RustRouteFileContent::from(http_presenter_code_config);

    file_content_config.function_name = route.name.clone();
    file_content_config.params = find_params(&route);

    // Extract use case information from route needs
    for need in &route.needs {
        if let HttpRouteNeed::UseCase(use_case) = need {
            file_content_config.use_case_name = use_case.name.clone();
            file_content_config.use_case_attr = use_case.name.to_snake_case();
            file_content_config.use_case_params = use_case.params.clone();
            file_content_config.use_case_error_type = format!("{}Error", use_case.name);
            file_content_config.error_mapping = use_case.error_mapping.clone();
            break;
        }
    }

    generated_routes.push(route.name.to_snake_case());

    create_file(&path, &file_content_config.to_string())
}

fn get_http_presenter_code_config(name: &str, config: &HttpAdapterConfig) -> Result<RustPresenterFileContent, String> {
    let mut rust_file_content = RustPresenterFileContent::new();
    let mut axum_imports_methods: HashSet<String> = HashSet::new();

    rust_file_content
        .headers
        .push_str("use common::HttpPresenter;\n");
    rust_file_content
        .headers
        .push_str("use auth::UserContext;\n");
    rust_file_content
        .headers
        .push_str("use common::{HttpResult, UseCase};\n");
    rust_file_content.headers.push_str("use common::HttpError;\n");
    rust_file_content.headers.push_str("use axum::http::StatusCode;\n");
    rust_file_content.headers.push_str("use std::sync::Arc;\n");
    rust_file_content
        .headers
        .push_str("use axum::{extract::{Path, State}, Json};\n");
    rust_file_content.struct_name = format!("{}HttpPresenter", name.to_title_case());
    for route in &config.routes {
        for need in &route.needs {
            if let HttpRouteNeed::UseCase(use_case) = need {
                let use_case_trait_name = use_case.name.clone();
                let use_case_trait_type =
                    format!("{}UseCaseTrait + Send + Sync + 'static", use_case.name);

                rust_file_content
                    .templates
                    .insert(use_case_trait_name.clone(), use_case_trait_type);
                rust_file_content.headers.push_str(&format!(
                    "use crate::applications::{}::*;\n",
                    use_case.name.to_snake_case()
                ));
                rust_file_content
                    .attributes
                    .insert(use_case.name.to_snake_case(), use_case_trait_name);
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
    rust_file_content.headers.push_str(&format!(
        "use axum::{{Router, routing::{{{}}}}};\n",
        axum_imports_methods
            .into_iter()
            .collect::<Vec<String>>()
            .join(", ")
    ));
    Ok(rust_file_content)
}

fn generate_http_adapter(name: &str, path: &str, config: &HttpAdapterConfig) -> Result<(), String> {
    create_folder(&http_folder_path(path))?;
    let presenter_config = get_http_presenter_code_config(name, config)?;
    let mut generated_modules = vec!["presenter".to_string()];

    for route in &config.routes {
        generate_route(path, route, &mut generated_modules, &presenter_config)?;
    }

    create_file(&http_file_path(path), &render_module_exports(&generated_modules))?;
    create_file(&http_presenter_file_path(path), &presenter_config.to_string())
}

fn generate_adapter(
    name: &str,
    path: &str,
    adapter: &CrateAdapter,
    modules: &mut Vec<String>,
) -> Result<(), String> {
    match &adapter.adapter_type {
        AdapterType::Http(config) => {
            generate_http_adapter(name, path, config)?;
            modules.push("http".to_string());
            Ok(())
        }
    }
}

pub fn generate_adapters(name: &str, path: &str, graph: Vec<CrateAdapter>) -> Result<(), String> {
    let mut adapter_modules = Vec::new();
    graph
        .iter()
        .try_for_each(|x| generate_adapter(name, path, x, &mut adapter_modules))?;

    create_file(&adapter_file_path(path), &render_module_exports(&adapter_modules))?;
    Ok(())
}
