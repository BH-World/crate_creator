use std::collections::HashMap;

#[derive(Debug)]
pub struct PsqlEntity {
    pub name: String,
    pub fields: Vec<(String, String)>,
}

#[derive(Debug)]
pub struct PsqlStorage {
    pub entities: Vec<PsqlEntity>,
}

#[derive(Debug)]
pub enum StorageKind {
    Psql(PsqlStorage),
}

#[derive(Debug)]
pub struct CrateInfrastructure {
    pub storages: Vec<StorageKind>,
}

fn parse_entity_fields(fields_json: &serde_json::Value) -> Result<Vec<(String, String)>, String> {
    let map = fields_json
        .as_object()
        .ok_or("Entity 'fields' should be an object")?;
    map.iter()
        .map(|(name, value)| {
            let type_str = value
                .as_str()
                .ok_or_else(|| format!("Field '{}' type should be a string", name))?;
            Ok((name.clone(), type_str.to_string()))
        })
        .collect()
}

fn parse_psql_entity(value: &serde_json::Value) -> Result<PsqlEntity, String> {
    let name = value
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("Entity is missing 'name'")?
        .to_string();
    let fields = parse_entity_fields(value.get("fields").ok_or("Entity is missing 'fields'")?)?;
    Ok(PsqlEntity { name, fields })
}

fn parse_psql_storage(value: &serde_json::Value) -> Result<PsqlStorage, String> {
    let entities_json = value
        .get("entities")
        .and_then(|v| v.as_array())
        .ok_or("Psql storage is missing 'entities' array")?;
    let entities = entities_json
        .iter()
        .map(parse_psql_entity)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PsqlStorage { entities })
}

fn parse_storage_kind(kind: &str, value: &serde_json::Value) -> Result<StorageKind, String> {
    match kind {
        "psql" => Ok(StorageKind::Psql(parse_psql_storage(value)?)),
        other => Err(format!("Unknown storage kind '{}'", other)),
    }
}

fn parse_infrastructure(value: &serde_json::Value) -> Result<CrateInfrastructure, String> {
    let storage_map = value
        .get("storage")
        .and_then(|v| v.as_object())
        .ok_or("Infrastructure is missing 'storage' object")?;
    let storages = storage_map
        .iter()
        .map(|(kind, v)| parse_storage_kind(kind.as_str(), v))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CrateInfrastructure { storages })
}

pub fn get_infrastructures(json: &serde_json::Value) -> Result<Vec<CrateInfrastructure>, String> {
    let infrastructures_json = json
        .get("infrastructures")
        .ok_or("You need an infrastructures field in your crate json")?;
    Ok(vec![parse_infrastructure(infrastructures_json)?])
}
