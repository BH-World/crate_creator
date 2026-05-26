use crate::error::ParseError;
use cc_core::ir::{
    AdapterType, AuthKind, CrateAdapter, HttpAdapterConfig, HttpMethod, HttpRoute, HttpRouteNeed,
    UseCaseCall,
};
use serde_json::Value;
use std::collections::HashMap;

fn parse_http_method(key: &str, path: &str) -> Result<HttpMethod, ParseError> {
    match key.to_uppercase().as_str() {
        "GET" => Ok(HttpMethod::GET),
        "POST" => Ok(HttpMethod::POST),
        "PUT" => Ok(HttpMethod::PUT),
        "DELETE" => Ok(HttpMethod::DELETE),
        "PATCH" => Ok(HttpMethod::PATCH),
        _ => Err(ParseError::unknown_variant(
            path,
            key,
            &["GET", "POST", "PUT", "DELETE", "PATCH"],
        )),
    }
}

fn parse_route_needs(json: &Value, path: &str) -> Result<Vec<HttpRouteNeed>, Vec<ParseError>> {
    let mut needs = Vec::new();
    let mut errors = Vec::new();

    if let Some(auth) = json.get("auth") {
        match auth.as_str() {
            Some("jwt") | Some("JWT") => needs.push(HttpRouteNeed::Auth(AuthKind::JWT)),
            Some(s) => errors.push(ParseError::unknown_variant(
                format!("{}.auth", path),
                s,
                &["jwt"],
            )),
            None => errors.push(ParseError::invalid_type(
                format!("{}.auth", path),
                "string",
                "other",
            )),
        }
    }
    if let Some(uc) = json.get("use_case") {
        match uc.as_object() {
            Some(obj) => {
                let uc_path = format!("{}.use_case", path);
                let name = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or_else(|| ParseError::missing(&uc_path, "name"));
                let params = obj
                    .get("params")
                    .and_then(Value::as_array)
                    .map(|v| {
                        v.iter()
                            .filter_map(Value::as_str)
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default();
                let body = obj
                    .get("body")
                    .map(|v| {
                        let map = match v.as_object() {
                            Some(m) => m,
                            None => {
                                return Err(vec![ParseError::invalid_type(
                                    format!("{}.body", uc_path),
                                    "object",
                                    "other",
                                )]);
                            }
                        };
                        let mut result = HashMap::new();
                        let mut errs = Vec::new();
                        for (k, v) in map {
                            match v.as_str() {
                                Some(t) => {
                                    result.insert(k.clone(), t.to_string());
                                }
                                None => errs.push(ParseError::invalid_type(
                                    format!("{}.body.{}", uc_path, k),
                                    "string",
                                    "other",
                                )),
                            }
                        }
                        if errs.is_empty() {
                            Ok(result)
                        } else {
                            Err(errs)
                        }
                    })
                    .transpose();
                let error_mapping = obj
                    .get("error_mapping")
                    .map(|v| {
                        let map = match v.as_object() {
                            Some(m) => m,
                            None => {
                                return Err(vec![ParseError::invalid_type(
                                    format!("{}.error_mapping", uc_path),
                                    "object",
                                    "other",
                                )]);
                            }
                        };
                        let mut result = HashMap::new();
                        let mut errs = Vec::new();
                        for (k, v) in map {
                            match v.as_str() {
                                Some(t) => {
                                    result.insert(k.clone(), t.to_string());
                                }
                                None => errs.push(ParseError::invalid_type(
                                    format!("{}.error_mapping.{}", uc_path, k),
                                    "string",
                                    "other",
                                )),
                            }
                        }
                        if errs.is_empty() {
                            Ok(result)
                        } else {
                            Err(errs)
                        }
                    })
                    .transpose();

                match (name, body, error_mapping) {
                    (Ok(n), Ok(b), Ok(e)) => needs.push(HttpRouteNeed::UseCase(UseCaseCall {
                        name: n,
                        params,
                        body: b.unwrap_or_default(),
                        error_mapping: e.unwrap_or_default(),
                    })),
                    (Err(e), _, _) => errors.push(e),
                    (_, Err(errs), _) => errors.extend(errs),
                    (_, _, Err(errs)) => errors.extend(errs),
                }
            }
            None => errors.push(ParseError::invalid_type(
                format!("{}.use_case", path),
                "object",
                "other",
            )),
        }
    }
    if errors.is_empty() {
        Ok(needs)
    } else {
        Err(errors)
    }
}

fn parse_route(key: &str, json: &Value, path: &str) -> Result<HttpRoute, Vec<ParseError>> {
    let mut errors = Vec::new();
    let method = parse_http_method(key, path)
        .map_err(|e| errors.push(e))
        .ok();
    let name = json
        .get("name")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ParseError::missing(path, "name"))
        .map_err(|e| errors.push(e));
    let route_path = json
        .get("path")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ParseError::missing(path, "path"))
        .map_err(|e| errors.push(e));
    let needs = parse_route_needs(json, path).map_err(|errs| errors.extend(errs));
    if errors.is_empty() {
        Ok(HttpRoute {
            method: method.unwrap(),
            name: name.unwrap(),
            path: route_path.unwrap(),
            needs: needs.unwrap(),
        })
    } else {
        Err(errors)
    }
}

fn parse_http_routes(json: &Value, path: &str) -> Result<Vec<HttpRoute>, Vec<ParseError>> {
    let routes = json
        .get("routes")
        .ok_or_else(|| vec![ParseError::missing(path, "routes")])?
        .as_object()
        .ok_or_else(|| {
            vec![ParseError::invalid_type(
                format!("{}.routes", path),
                "object",
                "other",
            )]
        })?;
    let mut all_errors = Vec::new();
    let mut result = Vec::new();
    for (key, value) in routes {
        let route_path = format!("{}.routes.{}", path, key);
        match value {
            Value::Object(obj) => {
                match parse_route(key, &Value::Object(obj.clone()), &route_path) {
                    Ok(r) => result.push(r),
                    Err(errs) => all_errors.extend(errs),
                }
            }
            Value::Array(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    match item.as_object() {
                        Some(obj) => match parse_route(
                            key,
                            &Value::Object(obj.clone()),
                            &format!("{}[{}]", route_path, i),
                        ) {
                            Ok(r) => result.push(r),
                            Err(errs) => all_errors.extend(errs),
                        },
                        None => all_errors.push(ParseError::invalid_type(
                            format!("{}[{}]", route_path, i),
                            "object",
                            "other",
                        )),
                    }
                }
            }
            _ => all_errors.push(ParseError::invalid_type(
                &route_path,
                "object or array",
                "other",
            )),
        }
    }
    if all_errors.is_empty() {
        Ok(result)
    } else {
        Err(all_errors)
    }
}

/// Parses the `adapters` section of a JSON config into `CrateAdapter` instances.
pub fn parse_adapters(json: &Value) -> Result<Vec<CrateAdapter>, Vec<ParseError>> {
    let adapters_json = json
        .get("adapters")
        .ok_or_else(|| vec![ParseError::missing("", "adapters")])?
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type("adapters", "object", "other")])?;
    let mut all_errors = Vec::new();
    let mut result = Vec::new();
    for (key, value) in adapters_json {
        let path = format!("adapters.{}", key);
        match key.as_str() {
            "http" => match parse_http_routes(value, &path) {
                Ok(routes) => result.push(CrateAdapter {
                    adapter_type: AdapterType::Http(HttpAdapterConfig { routes }),
                }),
                Err(errs) => all_errors.extend(errs),
            },
            k => all_errors.push(ParseError::unknown_variant(&path, k, &["http"])),
        }
    }
    if all_errors.is_empty() {
        Ok(result)
    } else {
        Err(all_errors)
    }
}
