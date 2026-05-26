use crate::error::ParseError;
use cc_core::ir::{
    ApplicationNeeds, ApplicationUseCase, CrateApplication, IOKind, Predicate, ReturnArg,
    ReturnCall, ReturnSpec, UserPermission,
};
use serde_json::Value;
use std::collections::HashMap;

fn parse_io_kind(type_str: &str) -> IOKind {
    if let Some(inner) = type_str.strip_suffix('?') {
        IOKind::Option(inner.to_string())
    } else if type_str.starts_with("Option<") && type_str.ends_with('>') {
        IOKind::Option(type_str[7..type_str.len() - 1].to_string())
    } else {
        IOKind::Value(type_str.to_string())
    }
}

fn parse_io_entry(
    raw_name: &str,
    kind_json: &Value,
    path: &str,
) -> Result<(String, IOKind), ParseError> {
    if let Some(stripped) = raw_name.strip_suffix('?') {
        let kind_str = kind_json.as_str().ok_or_else(|| {
            ParseError::invalid_type(format!("{}.{}", path, raw_name), "string", "other")
        })?;
        return Ok((stripped.to_string(), IOKind::Option(kind_str.to_string())));
    }
    let kind = match kind_json {
        Value::String(s) => parse_io_kind(s),
        Value::Array(arr) => {
            if arr.len() != 1 {
                return Err(ParseError::invalid_value(
                    format!("{}.{}", path, raw_name),
                    "[...]",
                    "array must have exactly one element",
                ));
            }
            let t = arr[0].as_str().ok_or_else(|| {
                ParseError::invalid_type(format!("{}.{}[0]", path, raw_name), "string", "other")
            })?;
            IOKind::Value(format!("Vec<{}>", t))
        }
        _ => {
            return Err(ParseError::invalid_type(
                format!("{}.{}", path, raw_name),
                "string or array",
                "other",
            ));
        }
    };
    Ok((raw_name.to_string(), kind))
}

fn parse_io(value: &Value, path: &str) -> Result<HashMap<String, IOKind>, Vec<ParseError>> {
    match value {
        Value::Object(map) => {
            let mut errors = Vec::new();
            let mut result = HashMap::new();
            for (k, v) in map {
                match parse_io_entry(k, v, path) {
                    Ok((name, kind)) => {
                        result.insert(name, kind);
                    }
                    Err(e) => errors.push(e),
                }
            }
            if errors.is_empty() {
                Ok(result)
            } else {
                Err(errors)
            }
        }
        Value::String(s) => {
            let mut m = HashMap::new();
            m.insert("value".to_string(), parse_io_kind(s));
            Ok(m)
        }
        Value::Array(arr) => {
            if arr.len() != 1 {
                return Err(vec![ParseError::invalid_value(
                    path,
                    "[...]",
                    "array must have exactly one element",
                )]);
            }
            let t = arr[0].as_str().ok_or_else(|| {
                vec![ParseError::invalid_type(
                    format!("{}[0]", path),
                    "string",
                    "other",
                )]
            })?;
            let mut m = HashMap::new();
            m.insert("items".to_string(), IOKind::Value(format!("Vec<{}>", t)));
            Ok(m)
        }
        _ => Err(vec![ParseError::invalid_type(
            path,
            "string, array, or object",
            "other",
        )]),
    }
}

fn parse_needs(
    needs_json: &Value,
    uc_path: &str,
) -> Result<Vec<ApplicationNeeds>, Vec<ParseError>> {
    let obj = needs_json.as_object().ok_or_else(|| {
        vec![ParseError::invalid_type(
            format!("{}.needs", uc_path),
            "object",
            "other",
        )]
    })?;
    let mut errors = Vec::new();
    let mut result = Vec::new();
    for (kind, value) in obj {
        let need_path = format!("{}.needs.{}", uc_path, kind);
        match kind.as_str() {
            "permission" => {
                let target = value
                    .get("target")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or_else(|| ParseError::missing(&need_path, "target"));
                let action = value
                    .get("action")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or_else(|| ParseError::missing(&need_path, "action"));
                match (target, action) {
                    (Ok(t), Ok(a)) => result.push(ApplicationNeeds::Permission(UserPermission {
                        target: t,
                        action: a,
                    })),
                    (Err(e), _) | (_, Err(e)) => errors.push(e),
                }
            }
            "storage" => match value.as_str() {
                Some(s) => result.push(ApplicationNeeds::Storage(s.to_string())),
                None => errors.push(ParseError::invalid_type(&need_path, "string", "other")),
            },
            k => errors.push(ParseError::unknown_variant(
                &need_path,
                k,
                &["permission", "storage"],
            )),
        }
    }
    if errors.is_empty() {
        Ok(result)
    } else {
        Err(errors)
    }
}

fn parse_errors_field(value: &Value, uc_path: &str) -> Result<Vec<String>, ParseError> {
    match value {
        Value::String(s) => Ok(vec![s.clone()]),
        Value::Array(arr) => arr
            .iter()
            .map(|v| {
                v.as_str().map(String::from).ok_or_else(|| {
                    ParseError::invalid_type(format!("{}.errors[]", uc_path), "string", "other")
                })
            })
            .collect(),
        Value::Object(map) => Ok(map.keys().cloned().collect()),
        _ => Err(ParseError::invalid_type(
            format!("{}.errors", uc_path),
            "string, array, or object",
            "other",
        )),
    }
}

fn parse_return_arg(path: &str, value: &Value) -> Result<ReturnArg, Vec<ParseError>> {
    match value {
        Value::String(s) => Ok(ReturnArg::Expr(s.clone())),
        Value::Object(map) => {
            let mut m = HashMap::new();
            let mut errors = Vec::new();
            for (k, v) in map {
                match v.as_str() {
                    Some(s) => {
                        m.insert(k.clone(), s.to_string());
                    }
                    None => errors.push(ParseError::invalid_type(
                        format!("{}.{}", path, k),
                        "string",
                        "other",
                    )),
                }
            }
            if errors.is_empty() {
                Ok(ReturnArg::Mapping(m))
            } else {
                Err(errors)
            }
        }
        Value::Array(arr) => {
            let mut args = Vec::new();
            let mut errors = Vec::new();
            for (i, item) in arr.iter().enumerate() {
                match parse_return_arg(&format!("{}[{}]", path, i), item) {
                    Ok(a) => args.push(a),
                    Err(errs) => errors.extend(errs),
                }
            }
            if errors.is_empty() {
                Ok(ReturnArg::Args(args))
            } else {
                Err(errors)
            }
        }
        _ => Err(vec![ParseError::invalid_type(
            path,
            "string, object, or array",
            "other",
        )]),
    }
}

fn parse_returns(value: &Value, uc_path: &str) -> Result<Option<ReturnSpec>, Vec<ParseError>> {
    if let Some(s) = value.as_str() {
        return Ok(Some(ReturnSpec {
            call: ReturnCall::Expr(s.to_string()),
            on_err: None,
            on_none: None,
        }));
    }
    let obj = value.as_object().ok_or_else(|| {
        vec![ParseError::invalid_type(
            format!("{}.returns", uc_path),
            "string or object",
            "other",
        )]
    })?;
    let target = obj.get("target").and_then(Value::as_str).ok_or_else(|| {
        vec![ParseError::missing(
            format!("{}.returns", uc_path),
            "target",
        )]
    })?;
    let on_err = obj.get("on_err").and_then(Value::as_str).map(String::from);
    let on_none = obj.get("on_none").and_then(Value::as_str).map(String::from);
    let ret_path = format!("{}.returns", uc_path);
    let call = match target {
        "storage" => {
            let method = obj
                .get("method")
                .and_then(Value::as_str)
                .ok_or_else(|| vec![ParseError::missing(&ret_path, "method")])?
                .to_string();
            let limit = obj
                .get("limit")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok());
            let offset = obj
                .get("offset")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok());
            let arg = obj
                .get("arg")
                .map(|v| parse_return_arg(&format!("{}.arg", ret_path), v))
                .transpose()?;
            let predicates = obj
                .get("predicates")
                .map(|preds| {
                    let arr = preds.as_array().ok_or_else(|| {
                        vec![ParseError::invalid_type(
                            format!("{}.predicates", ret_path),
                            "array",
                            "other",
                        )]
                    })?;
                    let mut v = Vec::new();
                    let mut errors = Vec::new();
                    for (i, p) in arr.iter().enumerate() {
                        let pp = format!("{}.predicates[{}]", ret_path, i);
                        let obj = p.as_object().ok_or_else(|| {
                            vec![ParseError::invalid_type(&pp, "object", "other")]
                        })?;
                        let field = obj
                            .get("field")
                            .and_then(Value::as_str)
                            .ok_or_else(|| ParseError::missing(&pp, "field"))
                            .map_err(|e| errors.push(e));
                        let operator = obj
                            .get("operator")
                            .and_then(Value::as_str)
                            .ok_or_else(|| ParseError::missing(&pp, "operator"))
                            .map_err(|e| errors.push(e));
                        let value = obj
                            .get("value")
                            .and_then(Value::as_str)
                            .ok_or_else(|| ParseError::missing(&pp, "value"))
                            .map_err(|e| errors.push(e));
                        if errors.is_empty() {
                            v.push(Predicate {
                                field: field.unwrap().to_string(),
                                operator: operator.unwrap().to_string(),
                                value: value.unwrap().to_string(),
                            });
                        }
                    }
                    if errors.is_empty() {
                        Ok(v)
                    } else {
                        Err(errors)
                    }
                })
                .transpose()?;
            ReturnCall::StorageCall {
                method,
                limit,
                offset,
                predicates,
                arg,
            }
        }
        "infrastructure" => {
            let method = obj
                .get("method")
                .and_then(Value::as_str)
                .ok_or_else(|| vec![ParseError::missing(&ret_path, "method")])?
                .to_string();
            let args = obj.get("args").and_then(Value::as_array).map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            });
            ReturnCall::InfrastructureCall { method, args }
        }
        "expr" => {
            let expr = obj
                .get("expr")
                .and_then(Value::as_str)
                .ok_or_else(|| vec![ParseError::missing(&ret_path, "expr")])?
                .to_string();
            ReturnCall::Expr(expr)
        }
        other => {
            return Err(vec![ParseError::unknown_variant(
                &ret_path,
                other,
                &["storage", "infrastructure", "expr"],
            )]);
        }
    };
    Ok(Some(ReturnSpec {
        call,
        on_err,
        on_none,
    }))
}

fn generate_templates(name: &str, needs: &[ApplicationNeeds]) -> HashMap<String, String> {
    let mut templates = HashMap::new();
    for need in needs {
        match need {
            ApplicationNeeds::Storage(_) => {
                let key = format!("{}Storage", name);
                let val = format!("{}StorageTrait", name);
                eprintln!("[parser_json] Generated template mapping: {} -> {}", key, val);
                templates.insert(key, val);
            }
            ApplicationNeeds::Permission(_) => {
                eprintln!("[parser_json] Generated template mapping: PermissionService -> PermissionServiceTrait");
                templates.insert("PermissionService".to_string(), "PermissionServiceTrait".to_string());
            }
        }
    }
    templates
}

fn parse_use_case(name: &str, uc_json: &Value) -> Result<ApplicationUseCase, Vec<ParseError>> {
    let uc_path = format!("applications.use_cases.{}", name);
    let mut all_errors = Vec::new();
    let ia = uc_json
        .get("ia")
        .map(|v| {
            v.as_str().map(String::from).ok_or_else(|| {
                ParseError::invalid_type(format!("{}.ia", uc_path), "string", "other")
            })
        })
        .transpose()
        .map_err(|e| all_errors.push(e))
        .unwrap_or(None);
    let inputs = match uc_json.get("input") {
        Some(v) => parse_io(v, &format!("{}.input", uc_path))
            .map_err(|errs| all_errors.extend(errs))
            .unwrap_or_default(),
        None => HashMap::new(),
    };
    let outputs = match uc_json.get("output") {
        Some(v) => parse_io(v, &format!("{}.output", uc_path))
            .map_err(|errs| all_errors.extend(errs))
            .unwrap_or_default(),
        None => HashMap::new(),
    };
    let mut needs = match uc_json.get("needs") {
        Some(v) => parse_needs(v, &uc_path)
            .map_err(|errs| all_errors.extend(errs))
            .unwrap_or_default(),
        None => vec![],
    };
    if let Some(storage_value) = uc_json.get("storage")
        && !needs
            .iter()
            .any(|n| matches!(n, ApplicationNeeds::Storage(_)))
    {
        match storage_value.as_str() {
            Some(s) => needs.push(ApplicationNeeds::Storage(s.to_string())),
            None => all_errors.push(ParseError::invalid_type(
                format!("{}.storage", uc_path),
                "string",
                "other",
            )),
        }
    }
    let errors = match uc_json.get("errors") {
        Some(v) => parse_errors_field(v, &uc_path)
            .map_err(|e| all_errors.push(e))
            .unwrap_or_default(),
        None => vec![],
    };
    let returns = match uc_json.get("returns") {
        Some(v) => parse_returns(v, &uc_path)
            .map_err(|errs| all_errors.extend(errs))
            .unwrap_or(None),
        None => None,
    };
    let templates = generate_templates(name, &needs);
    if all_errors.is_empty() {
        Ok(ApplicationUseCase {
            name: name.to_string(),
            ia,
            inputs,
            outputs,
            needs,
            errors,
            templates,
            returns,
        })
    } else {
        Err(all_errors)
    }
}

fn parse_use_cases(
    use_cases_json: &Value,
    path: &str,
) -> Result<Vec<ApplicationUseCase>, Vec<ParseError>> {
    let map = use_cases_json
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type(path, "object", "other")])?;
    let mut all_errors = Vec::new();
    let mut result = Vec::new();
    for (name, uc_json) in map {
        match parse_use_case(name, uc_json) {
            Ok(uc) => result.push(uc),
            Err(errs) => all_errors.extend(errs),
        }
    }
    if all_errors.is_empty() {
        Ok(result)
    } else {
        Err(all_errors)
    }
}

/// Parses the `applications` section of a JSON config into `CrateApplication` instances.
pub fn parse_applications(json: &Value) -> Result<Vec<CrateApplication>, Vec<ParseError>> {
    let apps_json = json
        .get("applications")
        .ok_or_else(|| vec![ParseError::missing("", "applications")])?;
    // Single application (has `use_cases` directly)
    if apps_json.get("use_cases").is_some() {
        let use_cases = parse_use_cases(
            apps_json.get("use_cases").unwrap(),
            "applications.use_cases",
        )?;
        return Ok(vec![CrateApplication { use_cases }]);
    }
    // Named applications
    let apps_map = apps_json
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type("applications", "object", "other")])?;
    let mut all_errors = Vec::new();
    let mut result = Vec::new();
    for (app_name, app_json) in apps_map {
        let uc_path = format!("applications.{}.use_cases", app_name);
        let uc_json = app_json.get("use_cases").ok_or_else(|| {
            vec![ParseError::missing(
                format!("applications.{}", app_name),
                "use_cases",
            )]
        });
        match uc_json {
            Ok(v) => match parse_use_cases(v, &uc_path) {
                Ok(uc) => result.push(CrateApplication { use_cases: uc }),
                Err(errs) => all_errors.extend(errs),
            },
            Err(errs) => all_errors.extend(errs),
        }
    }
    if all_errors.is_empty() {
        Ok(result)
    } else {
        Err(all_errors)
    }
}
