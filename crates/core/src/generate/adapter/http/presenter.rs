use crate::{
    error::CoreError,
    ir::{HttpAdapterConfig, HttpMethod, HttpRouteNeed},
};
use heck::{ToSnakeCase, ToTitleCase};
use std::{collections::HashMap, fmt};

/// Render data for a generated presenter struct.
#[derive(Debug)]
pub struct RustPresenterFileContent {
    pub headers: String,
    pub presenter_headers: String,
    pub struct_name: String,
    pub attributes: HashMap<String, String>,
    pub templates: HashMap<String, String>,
    pub routes: HashMap<(String, HttpMethod), String>,
}

impl Default for RustPresenterFileContent {
    fn default() -> Self {
        Self::new()
    }
}

impl RustPresenterFileContent {
    pub fn new() -> Self {
        Self {
            headers: String::new(),
            presenter_headers: String::new(),
            struct_name: String::new(),
            attributes: HashMap::new(),
            templates: HashMap::new(),
            routes: HashMap::new(),
        }
    }
}

fn render_route_path(path: &str) -> String {
    path.split('/')
        .map(|seg| {
            if seg.starts_with('{') && seg.ends_with('}') {
                let inner = &seg[1..seg.len() - 1];
                if let Some((name, _)) = inner.split_once(':') {
                    return format!("{{{}}}", name);
                }
            }
            seg.to_string()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn sorted_map_entries(map: &HashMap<String, String>) -> Vec<(&str, &str)> {
    let mut v: Vec<_> = map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    v.sort_by(|(a, _), (b, _)| a.cmp(b));
    v
}

fn sorted_route_entries(routes: &HashMap<(String, HttpMethod), String>) -> Vec<(&str, &str)> {
    let mut v: Vec<_> = routes
        .iter()
        .map(|((path, _), call)| (path.as_str(), call.as_str()))
        .collect();
    v.sort_by(|(a, _), (b, _)| a.cmp(b));
    v
}

impl fmt::Display for RustPresenterFileContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let template_entries = sorted_map_entries(&self.templates);
        let attribute_entries = sorted_map_entries(&self.attributes);
        let route_entries = sorted_route_entries(&self.routes);

        let template_names = template_entries
            .iter()
            .map(|(n, _)| (*n).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let template_bounds = template_entries
            .iter()
            .map(|(n, b)| format!("{}: {}", n, b))
            .collect::<Vec<_>>()
            .join(",\n\t");
        let struct_fields = attribute_entries
            .iter()
            .map(|(n, t)| format!("pub {}: {},", n, t))
            .collect::<Vec<_>>()
            .join("\n\t");
        let ctor_args = attribute_entries
            .iter()
            .map(|(n, t)| format!("{}: {}", n, t))
            .collect::<Vec<_>>()
            .join(",\n\t\t");
        let ctor_assignments = attribute_entries
            .iter()
            .map(|(n, _)| (*n).to_string())
            .collect::<Vec<_>>()
            .join(",\n\t\t\t");
        let router_routes = route_entries
            .iter()
            .map(|(path, call)| format!(".route(\"{}\", {})", render_route_path(path), call))
            .collect::<Vec<_>>()
            .join("\n\t\t\t");

        let template_str = include_str!("../../templates/rust_file/presenter.txt");
        let content = crate::generate::writer::apply_template(
            template_str,
            &[
                ("__HEADERS__", &self.presenter_headers),
                ("__STRUCT_NAME__", &self.struct_name),
                ("__TEMPLATE_NAMES__", &template_names),
                ("__TEMPLATE_BOUNDS__", &template_bounds),
                ("__STRUCT_FIELDS__", &struct_fields),
                ("__CTOR_ARGS__", &ctor_args),
                ("__CTOR_ASSIGNMENTS__", &ctor_assignments),
                ("__ROUTER_ROUTES__", &router_routes),
            ],
        );
        write!(f, "{}", content)
    }
}

/// Builds the presenter configuration from an HTTP adapter config.
pub fn build_presenter_config(
    name: &str,
    config: &HttpAdapterConfig,
) -> Result<RustPresenterFileContent, CoreError> {
    use std::collections::HashSet;
    let mut p = RustPresenterFileContent::new();
    let mut axum_methods: HashSet<String> = HashSet::new();
    let mut uc_imports: HashSet<String> = HashSet::new();

    p.headers
        .push_str("#![allow(unused_imports, unreachable_patterns, unused_variables)]\n");
    p.headers.push_str("use auth::UserContext;\n");
    p.headers.push_str("use common::HttpResult;\n");
    p.headers.push_str("use common::HttpError;\n");
    p.headers.push_str("use axum::http::StatusCode;\n");
    p.headers.push_str("use std::sync::Arc;\n");
    p.headers.push_str("use axum::{extract::State, Json};\n");
    p.presenter_headers.push_str("use common::HttpPresenter;\n");
    p.presenter_headers.push_str("use std::sync::Arc;\n");
    p.struct_name = format!("{}HttpPresenter", name.to_title_case().replace(' ', ""));

    for route in &config.routes {
        for need in &route.needs {
            if let HttpRouteNeed::UseCase(uc) = need {
                let trait_type = format!("{}UseCaseTrait + Send + Sync + 'static", uc.name);
                let module_name = uc.name.to_snake_case();
                p.templates.insert(uc.name.clone(), trait_type);
                p.attributes.insert(module_name.clone(), uc.name.clone());
                uc_imports.insert(module_name);
            }
        }
        p.routes.insert(
            (route.path.clone(), route.method.clone()),
            format!(
                "{}(Self::{})",
                route.method.to_string().to_lowercase(),
                route.name.to_snake_case()
            ),
        );
        axum_methods.insert(route.method.to_string().to_lowercase());
    }

    let mut methods: Vec<String> = axum_methods.into_iter().collect();
    methods.sort();
    p.presenter_headers.push_str(&format!(
        "use axum::{{Router, routing::{{{}}}}};\n",
        methods.join(", ")
    ));

    let mut sorted_uc: Vec<String> = uc_imports.into_iter().collect();
    sorted_uc.sort();
    for uc in sorted_uc {
        let line = format!("use crate::applications::{}::*;\n", uc);
        p.headers.push_str(&line);
        p.presenter_headers.push_str(&line);
    }

    Ok(p)
}
