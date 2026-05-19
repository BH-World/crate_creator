use heck::ToSnakeCase;
use std::collections::HashMap;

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

#[derive(Debug)]
pub struct RustRouteFileContent {
    pub headers: String,
    pub function_name: String,
    pub presenter_struct_name: String,
    pub presenter_template: HashMap<String, String>,
    pub params: HashMap<String, String>,
    pub use_case_name: String,
    pub use_case_attr: String,
    pub use_case_error_type: String,
    pub error_mapping: HashMap<String, String>,
}

impl From<&RustPresenterFileContent> for RustRouteFileContent {
    fn from(presenter_content: &RustPresenterFileContent) -> Self {
        Self {
            headers: presenter_content.headers.clone(),
            function_name: "".to_string(),
            presenter_struct_name: presenter_content.struct_name.clone(),
            presenter_template: presenter_content.templates.clone(),
            params: HashMap::new(),
            use_case_name: String::new(),
            use_case_attr: String::new(),
            use_case_error_type: String::new(),
            error_mapping: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct RustPresenterFileContent {
    pub headers: String,
    pub struct_name: String,
    pub attributes: HashMap<String, String>,
    pub templates: HashMap<String, String>,
    pub routes: HashMap<(String, HttpMethod), String>,
}

impl ToString for RustRouteFileContent {
    fn to_string(&self) -> String {
        let mut param_declarations = Vec::new();
        for (param_name, param_type) in sorted_map_entries(&self.params) {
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

        let handler_body = if self.use_case_name.is_empty() {
            "        // TODO: Implement handler logic\n        Ok(Json(serde_json::json!({})))".to_string()
        } else {
            let error_mapping_body = if self.error_mapping.is_empty() {
                "                format!(\"Use case error: {:?}\", e)".to_string()
            } else {
                let mapped_arms = self
                    .error_mapping
                    .iter()
                    .map(|(use_case_error, http_error)| {
                        let pattern = if use_case_error == "Unknown" {
                            format!("{}::Unknown(_)", self.use_case_error_type)
                        } else {
                            format!("{}::{}", self.use_case_error_type, use_case_error)
                        };
                        format!("                    {} => \"{}\".to_string(),", pattern, http_error)
                    })
                    .collect::<Vec<String>>()
                    .join("\n");

                format!(
                    "                match e {{\n{}\n                    _ => format!(\"Use case error: {{:?}}\", e),\n                }}",
                    mapped_arms
                )
            };

            format!(
                "        let input = {}Input {{}};\n        match presenter.{}.execute(input).await {{\n            Ok(output) => Ok(Json(serde_json::json!(output))),\n            Err(e) => Err({{\n{}\n            }}),\n        }}",
                self.use_case_name,
                self.use_case_attr,
                error_mapping_body
            )
        };

        let params_str = if param_declarations.is_empty() {
            String::new()
        } else {
            format!(",\n{}", param_declarations.join(",\n"))
        };

        format!(
            "{}

impl<{}> {}<{}>
where
    {}
{{
    pub(super) async fn {}(
        State(presenter): State<Arc<Self>>,
        _user_ctx: UserContext{}
    ) -> HttpResult {{
{}
    }}
}}",
            self.headers,
            template_names,
            self.presenter_struct_name,
            template_names,
            template_bounds,
            self.function_name.to_snake_case(),
            params_str,
            handler_body
        )
    }
}

impl RustPresenterFileContent {
    pub fn new() -> Self {
        Self {
            headers: String::new(),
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
            .map(|(name, ty)| format!("{}: {},", name, ty))
            .collect::<Vec<String>>()
            .join("\n\tpub(super) ");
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
            .map(|(path, route_call)| format!(".route(\"{}\", {})", path, route_call))
            .collect::<Vec<String>>()
            .join("\n\t\t\t");

        format!(
            "{}
pub struct {}<{}>
where
    {}
{{
    {}
}}

impl<
    {}
> {}<{}>
where
    {}
{{
    pub fn new(
        {}
    ) -> Self {{
        Self {{
            {}
        }}
    }}
}}

impl<
    {}
> HttpPresenter for {}<{}>
where
    {}
{{
    fn router(self: Arc<Self>) -> Router {{
        Router::new()
            {}
            .with_state(self)
    }}
}}",
            self.headers,
            self.struct_name,
            template_names,
            template_bounds,
            struct_fields,
            template_names,
            self.struct_name,
            template_names,
            template_bounds,
            ctor_args,
            ctor_assignments,
            template_names,
            self.struct_name,
            template_names,
            template_bounds,
            router_routes
        )
    }
}
