use std::collections::HashMap;

#[derive(Debug)]
pub enum IOKind {
    Value(String),
    Option(String),
}

#[derive(Debug)]
pub struct UserPermission {
    pub target: String,
    pub action: String,
}

#[derive(Debug)]
pub enum ApplicationNeeds {
    Permission(UserPermission),
    Storage(String),
}

#[derive(Debug)]
pub struct ApplicationUseCase {
    pub name: String,
    pub ia: Option<String>,
    pub inputs: HashMap<String, IOKind>,
    pub outputs: HashMap<String, IOKind>,
    pub needs: Vec<ApplicationNeeds>,
    pub errors: Vec<String>,
    pub templates: HashMap<String, String>,
    pub returns: Option<ReturnSpec>,
}

#[derive(Debug)]
pub struct Predicate {
    pub field: String,
    pub operator: String,
    pub value: String,
}

#[derive(Debug)]
pub enum ReturnCall {
    Expr(String),
    StorageCall {
        method: String,
        limit: Option<u32>,
        offset: Option<u32>,
        predicates: Option<Vec<Predicate>>,
        arg: Option<ReturnArg>,
    },
    InfrastructureCall {
        method: String,
        args: Option<Vec<String>>,
    },
}

#[derive(Debug)]
pub enum ReturnArg {
    Expr(String),
    Mapping(std::collections::HashMap<String, String>),
    Args(Vec<ReturnArg>),
}

#[derive(Debug)]
pub struct ReturnSpec {
    pub call: ReturnCall,
    pub on_err: Option<String>,
    pub on_none: Option<String>,
}

#[derive(Debug)]
pub struct CrateApplication {
    pub use_cases: Vec<ApplicationUseCase>,
}

fn parse_io_kind(type_str: &str) -> IOKind {
    if type_str.ends_with('?') {
        IOKind::Option(type_str[..type_str.len() - 1].to_string())
    } else if type_str.starts_with("Option<") && type_str.ends_with('>') {
        IOKind::Option(type_str[7..type_str.len() - 1].to_string())
    } else {
        IOKind::Value(type_str.to_string())
    }
}

fn vec_type(type_str: &str) -> IOKind {
    IOKind::Value(format!("Vec<{}>", type_str))
}

fn parse_io_kind_from_array(
    arr: &[serde_json::Value],
    field: &str,
    name: &str,
    uc: &str,
) -> Result<IOKind, String> {
    if arr.len() != 1 {
        return Err(format!(
            "Array for {} '{}' in '{}' should have exactly one type element",
            field, name, uc
        ));
    }
    let type_str = arr[0].as_str().ok_or_else(|| {
        format!(
            "Array element for {} '{}' in '{}' should be a string",
            field, name, uc
        )
    })?;
    Ok(vec_type(type_str))
}

fn parse_optional_field(
    raw_name: &str,
    kind_json: &serde_json::Value,
    field: &str,
    uc: &str,
) -> Result<(String, IOKind), String> {
    let kind_str = kind_json.as_str().ok_or_else(|| {
        format!(
            "Type for {} '{}' in '{}' should be a string",
            field, raw_name, uc
        )
    })?;
    let clean_name = raw_name[..raw_name.len() - 1].to_string();
    Ok((clean_name, IOKind::Option(kind_str.to_string())))
}

fn parse_io_entry(
    raw_name: &str,
    kind_json: &serde_json::Value,
    field: &str,
    uc: &str,
) -> Result<(String, IOKind), String> {
    if raw_name.ends_with('?') {
        return parse_optional_field(raw_name, kind_json, field, uc);
    }
    let kind = match kind_json {
        serde_json::Value::String(s) => parse_io_kind(s),
        serde_json::Value::Array(arr) => parse_io_kind_from_array(arr, field, raw_name, uc)?,
        _ => {
            return Err(format!(
                "Type for {} '{}' in '{}' should be a string or array",
                field, raw_name, uc
            ));
        }
    };
    Ok((raw_name.to_string(), kind))
}

fn parse_io_object(
    map: &serde_json::Map<String, serde_json::Value>,
    field: &str,
    uc: &str,
) -> Result<HashMap<String, IOKind>, String> {
    map.iter()
        .map(|(raw_name, kind_json)| parse_io_entry(raw_name, kind_json, field, uc))
        .collect()
}

fn parse_io_string(type_str: &str) -> HashMap<String, IOKind> {
    let mut map = HashMap::new();
    map.insert("value".to_string(), parse_io_kind(type_str));
    map
}

fn parse_io_array(
    arr: &Vec<serde_json::Value>,
    field: &str,
    uc: &str,
) -> Result<HashMap<String, IOKind>, String> {
    let kind = parse_io_kind_from_array(arr, field, "items", uc)?;
    let mut map = HashMap::new();
    map.insert("items".to_string(), kind);
    Ok(map)
}

fn parse_io(
    value: &serde_json::Value,
    field: &str,
    uc: &str,
) -> Result<HashMap<String, IOKind>, String> {
    match value {
        serde_json::Value::Object(map) => parse_io_object(map, field, uc),
        serde_json::Value::String(s) => Ok(parse_io_string(s)),
        serde_json::Value::Array(arr) => parse_io_array(arr, field, uc),
        _ => Err(format!(
            "The {} field for '{}' should be a string, array or object",
            field, uc
        )),
    }
}

fn parse_errors(value: &serde_json::Value, uc: &str) -> Result<Vec<String>, String> {
    match value {
        serde_json::Value::String(s) => Ok(vec![s.to_string()]),
        serde_json::Value::Array(arr) => {
            let mut errors = Vec::new();
            for item in arr {
                let err = item.as_str().ok_or_else(|| {
                    format!("The errors field for '{}' should contain strings", uc)
                })?;
                errors.push(err.to_string());
            }
            Ok(errors)
        }
        serde_json::Value::Object(map) => Ok(map.keys().cloned().collect()),
        _ => Err(format!(
            "The errors field for '{}' should be a string, array or object",
            uc
        )),
    }
}

fn parse_permission(value: &serde_json::Value, uc: &str) -> Result<ApplicationNeeds, String> {
    let target = value
        .get("target")
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("Permission in '{}' is missing 'target'", uc))?
        .to_string();
    let action = value
        .get("action")
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("Permission in '{}' is missing 'action'", uc))?
        .to_string();
    Ok(ApplicationNeeds::Permission(UserPermission {
        target,
        action,
    }))
}

fn parse_storage(value: &serde_json::Value, uc: &str) -> Result<ApplicationNeeds, String> {
    let key = value
        .as_str()
        .ok_or_else(|| format!("Storage need in '{}' should be a string", uc))?;
    Ok(ApplicationNeeds::Storage(key.to_string()))
}

fn parse_needs(needs_json: &serde_json::Value, uc: &str) -> Result<Vec<ApplicationNeeds>, String> {
    let obj = needs_json
        .as_object()
        .ok_or_else(|| format!("The needs field for '{}' should be an object", uc))?;
    obj.iter()
        .map(|(kind, value)| match kind.as_str() {
            "permission" => parse_permission(value, uc),
            "storage" => parse_storage(value, uc),
            other => Err(format!("Unknown need kind '{}' in '{}'", other, uc)),
        })
        .collect()
}

fn generate_templates(name: &str, needs: &[ApplicationNeeds]) -> HashMap<String, String> {
    let mut templates = HashMap::new();
    for need in needs {
        match need {
            ApplicationNeeds::Storage(_entity_name) => {
                let key = format!("{}Storage", name);
                let val = format!("{}StorageTrait", name);
                eprintln!("[parse] Generated template mapping: {} -> {}", key, val);
                templates.insert(key, val);
            }
            ApplicationNeeds::Permission(_) => {
                eprintln!("[parse] Generated template mapping: PermissionService -> PermissionServiceTrait");
                templates.insert(
                    "PermissionService".to_string(),
                    "PermissionServiceTrait".to_string(),
                );
            }
        }
    }
    templates
}

fn parse_use_case(name: &str, uc_json: &serde_json::Value) -> Result<ApplicationUseCase, String> {
    let ia = uc_json
        .get("ia")
        .map(|v| {
            v.as_str()
                .map(String::from)
                .ok_or_else(|| format!("The ia field for '{}' should be a string", name))
        })
        .transpose()?;
    let inputs = match uc_json.get("input") {
        Some(v) => parse_io(v, "input", name)?,
        None => HashMap::new(),
    };
    let outputs = match uc_json.get("output") {
        Some(v) => parse_io(v, "output", name)?,
        None => HashMap::new(),
    };
    let mut needs = match uc_json.get("needs") {
        Some(v) => parse_needs(v, name)?,
        None => vec![],
    };
    // Backward compatibility: allow top-level `storage` on a use case.
    if let Some(storage_value) = uc_json.get("storage") {
        let has_storage_need = needs
            .iter()
            .any(|need| matches!(need, ApplicationNeeds::Storage(_)));
        if !has_storage_need {
            needs.push(parse_storage(storage_value, name)?);
        }
    }
    let errors = match uc_json.get("errors") {
        Some(v) => parse_errors(v, name)?,
        None => vec![],
    };
    let templates = generate_templates(name, &needs);
    let returns = match uc_json.get("returns") {
        None => None,
        Some(v) => {
            if let Some(s) = v.as_str() {
                Some(ReturnSpec { call: ReturnCall::Expr(s.to_string()), on_err: None, on_none: None })
            } else if let Some(obj) = v.as_object() {
                // structured form: require a `target` field: "storage" | "infrastructure" | "expr"
                let target = obj.get("target").and_then(|t| t.as_str()).ok_or_else(|| format!("The returns object for '{}' must contain 'target'", name))?;
                let on_err = obj.get("on_err").and_then(|c| c.as_str()).map(String::from);
                let on_none = obj.get("on_none").and_then(|c| c.as_str()).map(String::from);
                match target {
                    "storage" => {
                        let method = obj.get("method").and_then(|m| m.as_str()).ok_or_else(|| format!("The returns for '{}' with target=storage must contain 'method'", name))?.to_string();
                        let limit = obj.get("limit").and_then(|n| n.as_u64()).and_then(|n| u32::try_from(n).ok());
                        let offset = obj.get("offset").and_then(|n| n.as_u64()).and_then(|n| u32::try_from(n).ok());
                        let arg = if let Some(a_val) = obj.get("arg") {
                            if a_val.is_string() {
                                Some(ReturnArg::Expr(a_val.as_str().unwrap().to_string()))
                            } else if a_val.is_object() {
                                let mut map = std::collections::HashMap::new();
                                for (k, v) in a_val.as_object().unwrap().iter() {
                                    let s = v.as_str().ok_or_else(|| format!("The returns.arg mapping for '{}' must contain string expressions", name))?;
                                    map.insert(k.clone(), s.to_string());
                                }
                                Some(ReturnArg::Mapping(map))
                            } else if let Some(arr) = a_val.as_array() {
                                let mut args = Vec::new();
                                for item in arr {
                                    if let Some(s) = item.as_str() {
                                        args.push(ReturnArg::Expr(s.to_string()));
                                    } else if let Some(map) = item.as_object() {
                                        let mut mapping = std::collections::HashMap::new();
                                        for (k, v) in map {
                                            let s = v.as_str().ok_or_else(|| format!("The returns.arg array for '{}' must contain string expressions", name))?;
                                            mapping.insert(k.clone(), s.to_string());
                                        }
                                        args.push(ReturnArg::Mapping(mapping));
                                    } else {
                                        return Err(format!("The returns.arg array for '{}' must contain only strings or objects", name));
                                    }
                                }
                                Some(ReturnArg::Args(args))
                            } else {
                                return Err(format!("The returns.arg for '{}' must be a string or an object mapping", name));
                            }
                        } else {
                            None
                        };
                        let predicates = if let Some(preds) = obj.get("predicates") {
                            let arr = preds.as_array().ok_or_else(|| format!("The returns.predicates for '{}' must be an array", name))?;
                            let mut v = Vec::new();
                            for p in arr {
                                let p_obj = p.as_object().ok_or_else(|| format!("Each predicate for '{}' must be an object", name))?;
                                let field = p_obj.get("field").and_then(|s| s.as_str()).ok_or_else(|| format!("Predicate missing 'field' in '{}'", name))?.to_string();
                                let operator = p_obj.get("operator").and_then(|s| s.as_str()).ok_or_else(|| format!("Predicate missing 'operator' in '{}'", name))?.to_string();
                                let value = p_obj.get("value").and_then(|s| s.as_str()).ok_or_else(|| format!("Predicate missing 'value' in '{}'", name))?.to_string();
                                v.push(Predicate { field, operator, value });
                            }
                            Some(v)
                        } else {
                            None
                        };
                        Some(ReturnSpec { call: ReturnCall::StorageCall { method, limit, offset, predicates, arg }, on_err, on_none })
                    }
                    "infrastructure" => {
                        let method = obj.get("method").and_then(|m| m.as_str()).ok_or_else(|| format!("The returns for '{}' with target=infrastructure must contain 'method'", name))?.to_string();
                        let args = obj.get("args").and_then(|a| a.as_array()).map(|arr| {
                            arr.iter().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<String>>()
                        });
                        Some(ReturnSpec { call: ReturnCall::InfrastructureCall { method, args }, on_err, on_none })
                    }
                    "expr" => {
                        let expr = obj.get("expr").and_then(|e| e.as_str()).ok_or_else(|| format!("The returns for '{}' with target=expr must contain 'expr'", name))?.to_string();
                        Some(ReturnSpec { call: ReturnCall::Expr(expr), on_err, on_none })
                    }
                    other => return Err(format!("Unknown returns.target '{}' for '{}', expected 'storage', 'infrastructure' or 'expr'", other, name)),
                }
            } else {
                return Err(format!("The returns field for '{}' should be a string or object", name));
            }
        }
    };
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
}

fn parse_use_cases(use_cases_json: &serde_json::Value) -> Result<Vec<ApplicationUseCase>, String> {
    let map = use_cases_json
        .as_object()
        .ok_or("The use_cases field should be an object")?;
    map.iter()
        .map(|(name, uc_json)| parse_use_case(name, uc_json))
        .collect()
}

fn parse_single_application(
    applications_json: &serde_json::Value,
) -> Result<Vec<CrateApplication>, String> {
    let use_cases = parse_use_cases(
        applications_json
            .get("use_cases")
            .ok_or("You need a use_cases field in your applications json")?,
    )?;
    Ok(vec![CrateApplication { use_cases }])
}

fn parse_named_applications(
    apps_map: &serde_json::Map<String, serde_json::Value>,
) -> Result<Vec<CrateApplication>, String> {
    apps_map
        .iter()
        .map(|(app_name, app_json)| {
            let use_cases_json = app_json.get("use_cases").ok_or_else(|| {
                format!("Application '{}' should have a use_cases field", app_name)
            })?;
            let use_cases = parse_use_cases(use_cases_json)?;
            Ok(CrateApplication { use_cases })
        })
        .collect()
}

pub fn get_applications(json: &serde_json::Value) -> Result<Vec<CrateApplication>, String> {
    let applications_json = json
        .get("applications")
        .ok_or("You need an applications field in your crate json")?;

    if applications_json.get("use_cases").is_some() {
        return parse_single_application(applications_json);
    }

    let apps_map = applications_json
        .as_object()
        .ok_or("The applications field should be an object")?;
    parse_named_applications(apps_map)
}
