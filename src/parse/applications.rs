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
                let err = item
                    .as_str()
                    .ok_or_else(|| format!("The errors field for '{}' should contain strings", uc))?;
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
                templates.insert(
                    format!("{}Storage", name),
                    format!("{}StorageTrait", name),
                );
            }
            ApplicationNeeds::Permission(_) => {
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
    Ok(ApplicationUseCase {
        name: name.to_string(),
        ia,
        inputs,
        outputs,
        needs,
        errors,
        templates,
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
