use crate::error::ParseError;
use cc_core::ir::{CrateDomain, DomainEntity, DomainPermissions};
use serde_json::Value;
use std::collections::HashMap;

fn parse_string_array(path: &str, value: &Value) -> Result<Vec<String>, Vec<ParseError>> {
    let arr = value
        .as_array()
        .ok_or_else(|| vec![ParseError::invalid_type(path, "array", "other")])?;
    let mut errors = Vec::new();
    let mut result = Vec::new();
    for (i, v) in arr.iter().enumerate() {
        match v.as_str() {
            Some(s) => result.push(s.to_string()),
            None => errors.push(ParseError::invalid_type(
                format!("{}[{}]", path, i),
                "string",
                "other",
            )),
        }
    }
    if errors.is_empty() {
        Ok(result)
    } else {
        Err(errors)
    }
}

fn parse_permissions(
    domains: &serde_json::Map<String, Value>,
) -> Result<Option<DomainPermissions>, Vec<ParseError>> {
    let Some(perms_json) = domains.get("permissions") else {
        return Ok(None);
    };
    let mut errors = Vec::new();
    let targets_val = perms_json
        .get("targets")
        .ok_or_else(|| ParseError::missing("domains.permissions", "targets"));
    let actions_val = perms_json
        .get("actions")
        .ok_or_else(|| ParseError::missing("domains.permissions", "actions"));
    let targets = match targets_val {
        Ok(v) => parse_string_array("domains.permissions.targets", v).unwrap_or_else(|e| {
            errors.extend(e);
            vec![]
        }),
        Err(e) => {
            errors.push(e);
            vec![]
        }
    };
    let actions = match actions_val {
        Ok(v) => parse_string_array("domains.permissions.actions", v).unwrap_or_else(|e| {
            errors.extend(e);
            vec![]
        }),
        Err(e) => {
            errors.push(e);
            vec![]
        }
    };
    if errors.is_empty() {
        Ok(Some(DomainPermissions { targets, actions }))
    } else {
        Err(errors)
    }
}

fn parse_entity(name: &str, fields_json: &Value) -> Result<DomainEntity, Vec<ParseError>> {
    let path = format!("domains.entities.{}", name);
    let obj = fields_json
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type(&path, "object", "other")])?;
    let mut errors = Vec::new();
    let mut fields = HashMap::new();
    for (field_name, field_type_json) in obj {
        match field_type_json.as_str() {
            Some(t) => {
                fields.insert(field_name.clone(), t.to_string());
            }
            None => errors.push(ParseError::invalid_type(
                format!("{}.{}", path, field_name),
                "string",
                "other",
            )),
        }
    }
    if errors.is_empty() {
        Ok(DomainEntity {
            name: name.to_string(),
            fields,
        })
    } else {
        Err(errors)
    }
}

/// Parses the `domains` section of a JSON config into `CrateDomain` instances.
pub fn parse_domains(json: &Value) -> Result<Vec<CrateDomain>, Vec<ParseError>> {
    let domains = json
        .get("domains")
        .ok_or_else(|| vec![ParseError::missing("", "domains")])?
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type("domains", "object", "other")])?;
    let entities_json = domains
        .get("entities")
        .ok_or_else(|| vec![ParseError::missing("domains", "entities")])?
        .as_object()
        .ok_or_else(|| {
            vec![ParseError::invalid_type(
                "domains.entities",
                "object",
                "other",
            )]
        })?;

    let mut all_errors = Vec::new();
    let mut entities = Vec::new();
    for (entity_name, fields_json) in entities_json {
        match parse_entity(entity_name, fields_json) {
            Ok(e) => entities.push(e),
            Err(errs) => all_errors.extend(errs),
        }
    }
    let permissions = match parse_permissions(domains) {
        Ok(p) => p,
        Err(errs) => {
            all_errors.extend(errs);
            None
        }
    };

    if all_errors.is_empty() {
        Ok(vec![CrateDomain {
            entities,
            permissions,
        }])
    } else {
        Err(all_errors)
    }
}
