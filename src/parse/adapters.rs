use serde_json::Value;
use std::collections::HashMap;

use crate::parse::get_key;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

impl ToString for HttpMethod {
    fn to_string(&self) -> String {
        match self {
            HttpMethod::GET => "GET".to_string(),
            HttpMethod::POST => "POST".to_string(),
            HttpMethod::PUT => "PUT".to_string(),
            HttpMethod::DELETE => "DELETE".to_string(),
            HttpMethod::PATCH => "PATCH".to_string(),
        }
    }
}

impl TryFrom<&str> for HttpMethod {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s.to_uppercase().as_str() {
            "GET" => Ok(HttpMethod::GET),
            "POST" => Ok(HttpMethod::POST),
            "PUT" => Ok(HttpMethod::PUT),
            "DELETE" => Ok(HttpMethod::DELETE),
            "PATCH" => Ok(HttpMethod::PATCH),
            _ => Err(format!("Unknown HTTP method: {}", s)),
        }
    }
}

#[derive(Debug)]
pub enum AuthKind {
    JWT,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct UseCaseCall {
    pub name: String,
    pub params: Vec<String>,
    pub body: HashMap<String, String>,
    pub error_mapping: HashMap<String, String>,
}

#[derive(Debug)]
pub enum HttpRouteNeed {
    Auth(AuthKind),
    UseCase(UseCaseCall),
}

#[derive(Debug)]
pub struct HttpRoute {
    pub method: HttpMethod,
    pub name: String,
    pub path: String,
    pub needs: Vec<HttpRouteNeed>,
}

#[derive(Debug)]
pub struct HttpAdapterConfig {
    pub routes: Vec<HttpRoute>,
}

#[derive(Debug)]
pub enum AdapterType {
    Http(HttpAdapterConfig),
}

#[derive(Debug)]
pub struct CrateAdapter {
    pub adapter_type: AdapterType,
}

fn parse_route_needs(json: &Value) -> Result<Vec<HttpRouteNeed>, String> {
    let mut needs = Vec::new();

    if let Some(auth) = json.get("auth") {
        if let Some(auth_str) = auth.as_str() {
            match auth_str.to_lowercase().as_str() {
                "jwt" => needs.push(HttpRouteNeed::Auth(AuthKind::JWT)),
                _ => return Err(format!("Unknown auth kind: {}", auth_str)),
            }
        } else {
            return Err("Expected 'auth' to be a string".to_string());
        }
    }
    if let Some(use_case) = json.get("use_case") {
        match use_case {
            Value::Object(obj) => {
                let name = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or("Expected 'name' in use_case".to_string())?;
                let params = obj
                    .get("params")
                    .and_then(Value::as_array)
                    .map(|v| {
                        v.iter()
                            .filter_map(Value::as_str)
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_else(Vec::new);
                let body = obj
                    .get("body")
                    .map(|v| {
                        let map = v.as_object().ok_or(
                            "Expected 'body' in use_case to be an object".to_string(),
                        )?;

                        map.iter()
                            .map(|(field_name, field_type)| {
                                let field_type_value = field_type
                                    .as_str()
                                    .ok_or_else(|| {
                                        format!(
                                            "Expected body field type for '{}' to be a string",
                                            field_name
                                        )
                                    })?
                                    .to_string();
                                Ok((field_name.clone(), field_type_value))
                            })
                            .collect::<Result<HashMap<String, String>, String>>()
                    })
                    .transpose()?
                    .unwrap_or_default();
                let error_mapping = obj
                    .get("error_mapping")
                    .map(|v| {
                        let map = v.as_object().ok_or(
                            "Expected 'error_mapping' in use_case to be an object".to_string(),
                        )?;

                        map.iter()
                            .map(|(use_case_error, http_error)| {
                                let http_error_value = http_error
                                    .as_str()
                                    .ok_or_else(|| {
                                        format!(
                                            "Expected HTTP error mapping value for '{}' to be a string",
                                            use_case_error
                                        )
                                    })?
                                    .to_string();
                                Ok((use_case_error.clone(), http_error_value))
                            })
                            .collect::<Result<HashMap<String, String>, String>>()
                    })
                    .transpose()?
                    .unwrap_or_default();

                needs.push(HttpRouteNeed::UseCase(UseCaseCall {
                    name,
                    params,
                    body,
                    error_mapping,
                }));
            }
            _ => return Err("Expected 'use_case' to be an object".to_string()),
        }
    }

    Ok(needs)
}

fn parse_route(key: &str, json: &Value) -> Result<HttpRoute, String> {
    Ok(HttpRoute {
        method: HttpMethod::try_from(key)?,
        name: json
            .get("name")
            .ok_or(format!("Expected 'name' to be present on route {}", key))?
            .as_str()
            .ok_or(format!("Expected 'name' to be a string on route {}", key))?
            .to_string(),
        path: json
            .get("path")
            .ok_or(format!("Expected 'path' to be present on route {}", key))?
            .as_str()
            .ok_or(format!("Expected 'path' to be a string on route {}", key))?
            .to_string(),
        needs: parse_route_needs(json)?,
    })
}
fn parse_routes(json: &Value) -> Result<Vec<HttpRoute>, String> {
    let routes = json
        .get("routes")
        .ok_or("Expected 'routes' to be present")?
        .as_object()
        .ok_or("Expected 'routes' to be an object")?;

    let mut result = Vec::new();

    for (key, value) in routes {
        match value {
            Value::Object(obj) => {
                result.push(parse_route(key, &Value::Object(obj.clone()))?);
            }
            Value::Array(arr) => {
                for item in arr {
                    match item {
                        Value::Object(obj) => {
                            result.push(parse_route(key, &Value::Object(obj.clone()))?);
                        }
                        _ => {
                            return Err(format!(
                                "Expected each route in '{}' to be an object",
                                key
                            ));
                        }
                    }
                }
            }
            _ => {
                return Err(format!(
                    "Expected route configuration for '{}' to be an object",
                    key
                ));
            }
        }
    }

    Ok(result)
}
fn parse_http_adapter(json: &Value) -> Result<HttpAdapterConfig, String> {
    if json.as_object().is_some() {
        Ok(HttpAdapterConfig {
            routes: parse_routes(json)?,
        })
    } else {
        Err("Invalid HTTP adapter configuration".to_string())
    }
}

fn parse_adapter_type(key: &str, json: &Value) -> Result<AdapterType, String> {
    match key {
        "http" => Ok(AdapterType::Http(parse_http_adapter(json)?)),
        _ => Err("Unknown adapter type".to_string()),
    }
}

fn parse_object_adapter(
    objs: &serde_json::Map<String, Value>,
) -> Result<Vec<CrateAdapter>, String> {
    Ok(objs
        .iter()
        .map(|(k, v)| {
            let adapter_type = parse_adapter_type(k, v)?;
            Ok(CrateAdapter { adapter_type })
        })
        .collect::<Result<Vec<CrateAdapter>, String>>()?)
}

pub fn get_adapters(json: &Value) -> Result<Vec<CrateAdapter>, String> {
    let adapters_json = get_key(json, "adapters")?;

    match adapters_json {
        Value::Object(obj) => parse_object_adapter(&obj),
        _ => Err("Unknown adapter type".to_string()),
    }
}
