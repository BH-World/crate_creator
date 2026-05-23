use heck::{ToSnakeCase, ToTitleCase};
use std::collections::{HashMap, HashSet};

use crate::generate::tools::apply_template;
use crate::parse::adapters::HttpMethod;
fn sorted_map_entries(map: &HashMap<String, String>) -> Vec<(&str, &str)> {
    let mut entries = map
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect::<Vec<(&str, &str)>>();
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    entries
}

fn sorted_route_entries(routes: &HashMap<(String, HttpMethod), String>) -> Vec<(&str, &str)> {
    let mut entries = routes
        .iter()
        .map(|((path, _), call)| (path.as_str(), call.as_str()))
        .collect::<Vec<(&str, &str)>>();
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    entries
}

fn render_route_path(path: &str) -> String {
    path
        .split('/')
        .map(|segment| {
            if segment.starts_with('{') && segment.ends_with('}') {
                let inner = &segment[1..segment.len() - 1];

                if let Some((name, _)) = inner.split_once(':') {
                    return format!("{{{}}}", name);
                }
            }

            segment.to_string()
        })
        .collect::<Vec<String>>()
        .join("/")
}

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
    fn from(presenter_content: &RustPresenterFileContent) -> Self {
        Self {
            headers: format!(
                "{}use crate::adapters::{};\n",
                presenter_content.headers,
                presenter_content.struct_name
            ),
            function_name: String::new(),
            presenter_struct_name: presenter_content.struct_name.clone(),
            presenter_template: presenter_content.templates.clone(),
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

#[derive(Debug)]
pub struct RustPresenterFileContent {
    pub headers: String,
    pub presenter_headers: String,
    pub struct_name: String,
    pub attributes: HashMap<String, String>,
    pub templates: HashMap<String, String>,
    pub routes: HashMap<(String, HttpMethod), String>,
}

impl ToString for RustRouteFileContent {
    fn to_string(&self) -> String {
        let mut param_declarations = Vec::new();
        let mut route_param_bindings = HashSet::new();
        for (param_name, param_type) in sorted_map_entries(&self.params) {
            let binding_name = param_name
                .strip_prefix("Path(")
                .and_then(|value| value.strip_suffix(')'))
                .unwrap_or(param_name)
                .to_string();
            route_param_bindings.insert(binding_name);
            param_declarations.push(format!("        {}: {}", param_name, param_type));
        }

        let presenter_templates = sorted_map_entries(&self.presenter_template);
        let template_names = presenter_templates
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect::<Vec<String>>()
            .join(", ");
        let template_bounds = presenter_templates
            .iter()
            .map(|(name, bound)| format!("{}: {}", name, bound))
            .collect::<Vec<String>>()
            .join(",\n    ");

        let input_entries = sorted_map_entries(&self.use_case_input_types);
        let body_field_entries = input_entries
            .iter()
            .filter(|(name, kind)| {
                !route_param_bindings.contains(*name)
                    && *name != "user_id"
                    && *kind != "UserId"
            })
            .copied()
            .collect::<Vec<(&str, &str)>>();

        let body_struct_name = format!("{}Body", self.function_name.to_title_case().replace(' ', ""));
        let body_struct = if body_field_entries.is_empty() {
            String::new()
        } else {
            format!(
                "\n#[derive(serde::Deserialize)]\npub(super) struct {} {{\n{}\n}}\n\n",
                body_struct_name,
                body_field_entries
                    .iter()
                    .map(|(name, kind)| format!("    pub {}: {},", name, kind))
                    .collect::<Vec<String>>()
                    .join("\n")
            )
        };

        let mut input_fields = Vec::new();
        for (param_name, param_type) in input_entries {
            let value = if param_name == "user_id" || param_type == "UserId" {
                "user_ctx.user_id".to_string()
            } else if route_param_bindings.contains(param_name) {
                // Assume the route param is already typed per JSON; use it directly.
                format!("{}", param_name)
            } else {
                format!("body.{}", param_name)
            };
            input_fields.push(format!("            {}: {},", param_name, value));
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
        // Use the declared variants from the application use case to render
        // explicit match arms for every possible enum variant. If a variant
        // has a mapping in `error_mapping`, use it; otherwise fallback to an
        // internal error for that variant. This keeps matches exhaustive
        // and avoids wildcard/unreachable pattern issues.
        for variant in self.error_variants.iter() {
            if variant == "Unknown" || variant.starts_with("Unknown(") {
                // Unknown carries a message
                error_arms.push(format!(
                    "                {}Error::Unknown(msg) => HttpError::internal(msg),",
                    self.use_case_name
                ));
            } else {
                // Specific variant name (strip any args)
                let name = variant
                    .split('(')
                    .next()
                    .unwrap_or(variant)
                    .trim();

                if let Some(http_error) = self.error_mapping.get(name) {
                    error_arms.push(format!(
                        "                {}Error::{} => HttpError::new(StatusCode::{}, \"{}\"),",
                        self.use_case_name,
                        name,
                        http_error,
                        http_error
                    ));
                } else {
                    error_arms.push(format!(
                        "                {}Error::{} => HttpError::internal(\"{} error\".to_string()),",
                        self.use_case_name,
                        name,
                        name
                    ));
                }
            }
        }

        let body_param = if body_field_entries.is_empty() {
            String::new()
        } else {
            format!(",\n        Json(body): Json<{}>", body_struct_name)
        };

        let handler_body = format!(
            "{input_block}\n        match presenter.{use_case_attr}.execute(user_ctx.user_id, input).await {{\n            Ok(output) => Ok(Json(serde_json::json!(output))),\n            Err(e) => Err(match e {{\n{error_arms}\n            }}),\n        }}",
            input_block = input_block,
            use_case_attr = self.use_case_attr,
            error_arms = error_arms.join("\n")
        );

        let mut params_str = String::new();

        if !body_param.is_empty() {
            params_str.push_str(&body_param);
        }

        if !param_declarations.is_empty() {
            if !params_str.is_empty() {
                params_str.push_str(",\n");
            } else {
                params_str.push_str(",\n");
            }

            params_str.push_str(&param_declarations.join(",\n"));
        }

        apply_template(
            include_str!("templates/rust_file/route.txt"),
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
        )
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

impl ToString for RustPresenterFileContent {
    fn to_string(&self) -> String {
        let template_entries = sorted_map_entries(&self.templates);
        let attribute_entries = sorted_map_entries(&self.attributes);
        let route_entries = sorted_route_entries(&self.routes);

        let template_names = template_entries
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect::<Vec<String>>()
            .join(", ");
        let template_bounds = template_entries
            .iter()
            .map(|(name, bound)| format!("{}: {}", name, bound))
            .collect::<Vec<String>>()
            .join(",\n\t");
            let struct_fields = attribute_entries
                .iter()
                .map(|(name, ty)| format!("pub {}: {},", name, ty))
                .collect::<Vec<String>>()
                .join("\n\t");
        let ctor_args = attribute_entries
            .iter()
            .map(|(name, ty)| format!("{}: {}", name, ty))
            .collect::<Vec<String>>()
            .join(",\n\t\t");
        let ctor_assignments = attribute_entries
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect::<Vec<String>>()
            .join(",\n\t\t\t");
        let router_routes = route_entries
            .iter()
            .map(|(path, route_call)| format!(".route(\"{}\", {})", render_route_path(path), route_call))
            .collect::<Vec<String>>()
            .join("\n\t\t\t");

        apply_template(
            include_str!("templates/rust_file/presenter.txt"),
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
        )
    }
}

#[cfg(test)]
mod tests {
    use super::render_route_path;

    #[test]
    fn render_route_path_strips_type_annotations() {
        assert_eq!(render_route_path("/instances/{id:EntityId}"), "/instances/{id}");
        assert_eq!(render_route_path("/inventories/{inventory_id:EntityId}/instances"), "/inventories/{inventory_id}/instances");
    }
}
