use crate::error::ParseError;
use cc_core::ir::{CrateInfrastructure, PsqlEntity, PsqlStorage, StorageKind};
use serde_json::Value;

fn parse_entity_fields(
    path: &str,
    fields_json: &Value,
) -> Result<Vec<(String, String)>, Vec<ParseError>> {
    let map = fields_json
        .as_object()
        .ok_or_else(|| vec![ParseError::invalid_type(path, "object", "other")])?;
    let mut errors = Vec::new();
    let mut fields = Vec::new();
    for (name, value) in map {
        match value.as_str() {
            Some(t) => fields.push((name.clone(), t.to_string())),
            None => errors.push(ParseError::invalid_type(
                format!("{}.{}", path, name),
                "string",
                "other",
            )),
        }
    }
    if errors.is_empty() {
        Ok(fields)
    } else {
        Err(errors)
    }
}

fn parse_psql_entity(path: &str, value: &Value) -> Result<PsqlEntity, Vec<ParseError>> {
    let mut errors = Vec::new();
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| ParseError::missing(path, "name"))
        .map_err(|e| errors.push(e));
    let fields = match value.get("fields") {
        Some(f) => {
            parse_entity_fields(&format!("{}.fields", path), f).map_err(|errs| errors.extend(errs))
        }
        None => {
            errors.push(ParseError::missing(path, "fields"));
            Err(())
        }
    };
    if errors.is_empty() {
        Ok(PsqlEntity {
            name: name.unwrap(),
            fields: fields.unwrap(),
        })
    } else {
        Err(errors)
    }
}

fn parse_psql_storage(path: &str, value: &Value) -> Result<PsqlStorage, Vec<ParseError>> {
    let entities_json = value
        .get("entities")
        .ok_or_else(|| vec![ParseError::missing(path, "entities")])?
        .as_array()
        .ok_or_else(|| {
            vec![ParseError::invalid_type(
                format!("{}.entities", path),
                "array",
                "other",
            )]
        })?;
    let mut all_errors = Vec::new();
    let mut entities = Vec::new();
    for (i, e) in entities_json.iter().enumerate() {
        match parse_psql_entity(&format!("{}.entities[{}]", path, i), e) {
            Ok(entity) => entities.push(entity),
            Err(errs) => all_errors.extend(errs),
        }
    }
    if all_errors.is_empty() {
        Ok(PsqlStorage { entities })
    } else {
        Err(all_errors)
    }
}

/// Parses the `infrastructures` section of a JSON config into `CrateInfrastructure` instances.
pub fn parse_infrastructures(json: &Value) -> Result<Vec<CrateInfrastructure>, Vec<ParseError>> {
    let infra_json = json
        .get("infrastructures")
        .ok_or_else(|| vec![ParseError::missing("", "infrastructures")])?;
    let storage_map = infra_json
        .get("storage")
        .ok_or_else(|| vec![ParseError::missing("infrastructures", "storage")])?
        .as_object()
        .ok_or_else(|| {
            vec![ParseError::invalid_type(
                "infrastructures.storage",
                "object",
                "other",
            )]
        })?;
    let mut all_errors = Vec::new();
    let mut storages = Vec::new();
    for (kind, value) in storage_map {
        let path = format!("infrastructures.storage.{}", kind);
        match kind.as_str() {
            "psql" => match parse_psql_storage(&path, value) {
                Ok(psql) => storages.push(StorageKind::Psql(psql)),
                Err(errs) => all_errors.extend(errs),
            },
            k => all_errors.push(ParseError::unknown_variant(&path, k, &["psql"])),
        }
    }
    if all_errors.is_empty() {
        Ok(vec![CrateInfrastructure { storages }])
    } else {
        Err(all_errors)
    }
}
