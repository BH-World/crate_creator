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
    pub use_case_params: Vec<String>,
    pub use_case_error_type: String,
    pub error_mapping: HashMap<String, String>,
}

impl From<&RustPresenterFileContent> for RustRouteFileContent {
    fn from(presenter_content: &RustPresenterFileContent) -> Self {
        Self {
            headers: format!(
                "{}use crate::{};\n",
                presenter_content.headers,
                presenter_content.struct_name
            ),
            function_name: "".to_string(),
            presenter_struct_name: presenter_content.struct_name.clone(),
            presenter_template: presenter_content.templates.clone(),
            params: HashMap::new(),
            use_case_name: String::new(),
            use_case_attr: String::new(),
            use_case_params: Vec::new(),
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
        let mut route_param_bindings = Vec::new();
        for (param_name, param_type) in sorted_map_entries(&self.params) {
            let binding_name = param_name
                .strip_prefix("Path(")
                .and_then(|value| value.strip_suffix(')'))
                .unwrap_or(param_name)
                .to_string();
            route_param_bindings.push(binding_name);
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

        let mut input_fields = Vec::new();
        for param_name in &self.use_case_params {
            let value = if param_name == "user_id" {
                "user_ctx.user_id".to_string()
            } else if route_param_bindings.contains(param_name) {
                param_name.clone()
            } else {
                "Default::default()".to_string()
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
        for (use_case_error, http_error) in sorted_map_entries(&self.error_mapping) {
            if use_case_error == "Unknown" {
                error_arms.push(format!(
                    "                {}Error::Unknown(msg) => HttpError::internal(msg),",
                    self.use_case_name
                ));
            } else {
                error_arms.push(format!(
                    "                {}Error::{} => HttpError::new(StatusCode::{}, \"{}\"),",
                    self.use_case_name,
                    use_case_error,
                    http_error,
                    http_error
                ));
            }
        }

        if !self.error_mapping.contains_key("Unknown") {
            error_arms.push(format!(
                "                {}Error::Unknown(msg) => HttpError::internal(msg),",
                self.use_case_name
            ));
        }

        let handler_body = format!(
            "{input_block}\n        match presenter.{use_case_attr}.execute(user_ctx.user_id, input).await {{\n            Ok(output) => Ok(Json(serde_json::json!(output))),\n            Err(e) => Err(match e {{\n{error_arms}\n            }}),\n        }}",
            input_block = input_block,
            use_case_attr = self.use_case_attr,
            error_arms = error_arms.join("\n")
        );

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
        user_ctx: UserContext{}
    ) -> HttpResult<serde_json::Value> {{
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
