use super::presenter::RustPresenterFileContent;
use crate::{
    error::CoreError,
    generate::writer::{apply_template, write_file},
    ir::{ApplicationNeeds, ApplicationUseCase, CrateApplication, HttpRoute, HttpRouteNeed},
};
use heck::{ToSnakeCase, ToTitleCase};
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

/// Render data for a generated route handler file.
#[derive(Debug)]
pub struct RustRouteFileContent {
    pub headers: String,
    pub function_name: String,
    pub presenter_struct_name: String,
    pub presenter_template: HashMap<String, String>,
    pub params: HashMap<String, String>,
    pub use_case_name: String,
    pub use_case_attr: String,
    pub use_case_params: Vec<String>,
    pub use_case_input_types: HashMap<String, String>,
    pub use_case_error_type: String,
    pub error_mapping: HashMap<String, String>,
    pub error_variants: Vec<String>,
}

impl From<&RustPresenterFileContent> for RustRouteFileContent {
    fn from(p: &RustPresenterFileContent) -> Self {
        Self {
            headers: p.headers.clone(),
            function_name: String::new(),
            presenter_struct_name: p.struct_name.clone(),
            presenter_template: p.templates.clone(),
            params: HashMap::new(),
            use_case_name: String::new(),
            use_case_attr: String::new(),
            use_case_params: Vec::new(),
            use_case_input_types: HashMap::new(),
            use_case_error_type: String::new(),
            error_mapping: HashMap::new(),
            error_variants: Vec::new(),
        }
    }
}

fn sorted_map(map: &HashMap<String, String>) -> Vec<(&str, &str)> {
    let mut v: Vec<_> = map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    v.sort_by(|(a, _), (b, _)| a.cmp(b));
    v
}

impl fmt::Display for RustRouteFileContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut param_declarations = Vec::new();
        let mut route_param_bindings: HashSet<String> = HashSet::new();
        for (param_name, param_type) in sorted_map(&self.params) {
            let binding = param_name
                .strip_prefix("Path(")
                .and_then(|v| v.strip_suffix(')'))
                .unwrap_or(param_name)
                .to_string();
            route_param_bindings.insert(binding);
            param_declarations.push(format!("        {}: {}", param_name, param_type));
        }
        let presenter_templates = sorted_map(&self.presenter_template);
        let template_names = presenter_templates
            .iter()
            .map(|(n, _)| (*n).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let template_bounds = presenter_templates
            .iter()
            .map(|(n, b)| format!("{}: {}", n, b))
            .collect::<Vec<_>>()
            .join(",\n    ");
        let input_entries = sorted_map(&self.use_case_input_types);
        let body_entries: Vec<_> = input_entries
            .iter()
            .filter(|(n, k)| {
                !route_param_bindings.contains(*n) && *n != "user_id" && *k != "UserId"
            })
            .copied()
            .collect();
        let body_struct_name = format!(
            "{}Body",
            self.function_name.to_title_case().replace(' ', "")
        );
        let body_struct = if body_entries.is_empty() {
            String::new()
        } else {
            format!(
                "\n#[derive(serde::Deserialize)]\npub(super) struct {} {{\n{}\n}}\n\n",
                body_struct_name,
                body_entries
                    .iter()
                    .map(|(n, k)| format!("    pub {}: {},", n, k))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let mut input_fields = Vec::new();
        for (pn, pt) in &input_entries {
            let value = if *pn == "user_id" || *pt == "UserId" {
                "user_ctx.user_id".to_string()
            } else if route_param_bindings.contains(*pn) {
                pn.to_string()
            } else {
                format!("body.{}", pn)
            };
            input_fields.push(format!("            {}: {},", pn, value));
        }
        let input_block = if input_fields.is_empty() {
            format!("        let input = {}Input {{}};", self.use_case_name)
        } else {
            format!(
                "        let input = {}Input {{\n{}\n        }};",
                self.use_case_name,
                input_fields.join("\n")
            )
        };
        let mut error_arms = Vec::new();
        for variant in &self.error_variants {
            if variant == "Unknown" || variant.starts_with("Unknown(") {
                error_arms.push(format!(
                    "                {}Error::Unknown(msg) => HttpError::internal(msg),",
                    self.use_case_name
                ));
            } else {
                let name = variant.split('(').next().unwrap_or(variant).trim();
                if let Some(http_error) = self.error_mapping.get(name) {
                    error_arms.push(format!(
                        "                {}Error::{} => HttpError::new(StatusCode::{}, \"{}\"),",
                        self.use_case_name, name, http_error, http_error
                    ));
                } else {
                    error_arms.push(format!("                {}Error::{} => HttpError::internal(\"{} error\".to_string()),", self.use_case_name, name, name));
                }
            }
        }
        let handler_body = format!(
            "{}\n        match presenter.{}.execute(user_ctx.user_id, input).await {{\n            Ok(output) => Ok(Json(serde_json::json!(output))),\n            Err(e) => Err(match e {{\n{}\n            }}),\n        }}",
            input_block,
            self.use_case_attr,
            error_arms.join("\n")
        );
        let mut params_list = Vec::new();
        if !param_declarations.is_empty() {
            params_list.extend(param_declarations.iter().cloned());
        }
        if !body_entries.is_empty() {
            params_list.push(format!("        Json(body): Json<{}>", body_struct_name));
        }
        let params_str = if params_list.is_empty() {
            String::new()
        } else {
            format!(",\n{}", params_list.join(",\n"))
        };
        let content = apply_template(
            include_str!("../../templates/rust_file/route.txt"),
            &[
                ("__HEADERS__", &self.headers),
                ("__BODY_STRUCT__", &body_struct),
                ("__TEMPLATE_NAMES__", &template_names),
                ("__PRESENTER_STRUCT_NAME__", &self.presenter_struct_name),
                ("__TEMPLATE_BOUNDS__", &template_bounds),
                ("__FUNCTION_NAME__", &self.function_name.to_snake_case()),
                ("__PARAMS__", &params_str),
                ("__HANDLER_BODY__", &handler_body),
            ],
        );
        write!(f, "{}", content)
    }
}

pub fn route_param_type_imports(route: &HttpRoute) -> HashSet<String> {
    let mut imports = HashSet::new();
    for seg in route.path.split('/') {
        if seg.starts_with('{')
            && seg.ends_with('}')
            && let Some((_, type_str)) = seg[1..seg.len() - 1].split_once(':')
        {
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
    imports
}

fn find_params(route: &HttpRoute) -> HashMap<String, String> {
    let mut params = HashMap::new();
    for seg in route.path.split('/') {
        if seg.starts_with('{') && seg.ends_with('}') {
            let inner = &seg[1..seg.len() - 1];
            let (name, type_str) = inner
                .split_once(':')
                .map(|(n, t)| (n.to_string(), t.to_string()))
                .unwrap_or_else(|| (inner.to_string(), "String".to_string()));
            params.insert(format!("Path({})", name), format!("Path<{}>", type_str));
        }
    }
    params
}

fn route_path_param_types(route: &HttpRoute) -> HashMap<String, String> {
    let mut params = HashMap::new();
    for seg in route.path.split('/') {
        if seg.starts_with('{') && seg.ends_with('}') {
            let inner = &seg[1..seg.len() - 1];
            let (name, type_str) = inner
                .split_once(':')
                .map(|(n, t)| (n.to_string(), t.to_string()))
                .unwrap_or_else(|| (inner.to_string(), "String".to_string()));
            params.insert(name, type_str);
        }
    }
    params
}

fn find_use_case<'a>(apps: &'a [CrateApplication], name: &str) -> Option<&'a ApplicationUseCase> {
    apps.iter()
        .flat_map(|a| a.use_cases.iter())
        .find(|uc| uc.name == name)
}

fn route_use_case_input_types(
    route: &HttpRoute,
    call: &crate::ir::UseCaseCall,
    app_uc: &ApplicationUseCase,
) -> HashMap<String, String> {
    let mut types = HashMap::new();
    let path_types = route_path_param_types(route);
    for p in &call.params {
        if let Some(t) = path_types.get(p) {
            types.insert(p.clone(), t.clone());
        } else if let Some(t) = call.body.get(p) {
            types.insert(p.clone(), t.clone());
        } else if let Some(k) = app_uc.inputs.get(p) {
            types.insert(
                p.clone(),
                crate::generate::application::use_case_helpers::io_kind_to_string(k),
            );
        }
    }
    for (f, t) in &call.body {
        types.entry(f.clone()).or_insert(t.clone());
    }
    for (f, k) in &app_uc.inputs {
        let type_name = crate::generate::application::use_case_helpers::io_kind_to_string(k);
        if f == "user_id" || type_name == "UserId" {
            types.insert(f.clone(), type_name);
        } else if let Some(t) = path_types.get(f) {
            types.insert(f.clone(), t.clone());
        } else if let Some(t) = call.body.get(f) {
            types.insert(f.clone(), t.clone());
        } else {
            types.insert(f.clone(), type_name);
        }
    }
    types
}

/// Generates a single route handler file.
pub fn generate_route(
    path: &str,
    route: &HttpRoute,
    apps: &[CrateApplication],
    modules: &mut Vec<String>,
    presenter: &RustPresenterFileContent,
    route_headers: &str,
) -> Result<(), CoreError> {
    let file_path = format!("{}/src/adapters/http/{}.rs", path, route.name);
    let mut config = RustRouteFileContent::from(presenter);

    let mut local_headers = route_headers.to_string();
    for imp in route_param_type_imports(route) {
        if !local_headers.contains(&imp) {
            local_headers.push_str(&format!("{}\n", imp));
        }
    }
    config.headers = format!(
        "{}use crate::adapters::http::presenter::{};\n",
        local_headers, presenter.struct_name
    );
    config.function_name = route.name.clone();
    config.params = find_params(route);

    for need in &route.needs {
        if let HttpRouteNeed::UseCase(uc_call) = need {
            let app_uc = find_use_case(apps, &uc_call.name).ok_or_else(|| {
                crate::error::GenerateError::Template {
                    template: "route".to_string(),
                    reason: format!("HTTP route references unknown use case '{}'", uc_call.name),
                }
            })?;
            config.use_case_name = uc_call.name.clone();
            config.use_case_attr = uc_call.name.to_snake_case();
            config.use_case_params = uc_call.params.clone();
            config.use_case_input_types = route_use_case_input_types(route, uc_call, app_uc);
            config.use_case_error_type = format!("{}Error", uc_call.name);
            config.error_mapping = uc_call.error_mapping.clone();
            let mut evars = app_uc.errors.clone();
            let has_id =
                app_uc.inputs.contains_key("id") || uc_call.params.iter().any(|p| p == "id");
            let needs_forbidden = app_uc
                .needs
                .iter()
                .any(|n| matches!(n, ApplicationNeeds::Permission(_)));
            let needs_not_found = app_uc.needs.iter().any(|n| matches!(n, ApplicationNeeds::Permission(p) if p.action == "read" || p.action == "update"));
            if needs_forbidden && !evars.iter().any(|e| e.starts_with("Forbidden")) {
                evars.insert(0, "Forbidden".to_string());
            }
            if needs_not_found && has_id && !evars.iter().any(|e| e.starts_with("NotFound")) {
                evars.insert(0, "NotFound".to_string());
            }
            if !evars.iter().any(|e| e.starts_with("Unknown")) {
                evars.push("Unknown(String)".to_string());
            }
            config.error_variants = evars;
            if !config.params.is_empty() {
                config.headers.push_str("use axum::extract::Path;\n");
            }
            break;
        }
    }

    modules.push(route.name.to_snake_case());
    write_file(&file_path, &format!("{}", config))?;
    Ok(())
}
