use std::collections::HashMap;

#[derive(Debug)]
pub struct DomainEntity {
    pub name: String,
    pub fields: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct DomainPermissions {
    pub targets: Vec<String>,
    pub actions: Vec<String>,
}

#[derive(Debug)]
pub struct CrateDomain {
    pub entities: Vec<DomainEntity>,
    pub permissions: Option<DomainPermissions>,
}

fn parse_string_array(field_name: &str, value: &serde_json::Value) -> Result<Vec<String>, String> {
    let values = value
        .as_array()
        .ok_or_else(|| format!("The '{}' field should be an array", field_name))?;

    values
        .iter()
        .map(|v| {
            v.as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| format!("Every '{}' value should be a string", field_name))
        })
        .collect()
}

fn parse_permissions(domains: &serde_json::Map<String, serde_json::Value>) -> Result<Option<DomainPermissions>, String> {
    let Some(permissions_json) = domains.get("permissions") else {
        return Ok(None);
    };

    let targets = parse_string_array(
        "permissions.targets",
        permissions_json
            .get("targets")
            .ok_or("The permissions field should have a 'targets' array")?,
    )?;
    let actions = parse_string_array(
        "permissions.actions",
        permissions_json
            .get("actions")
            .ok_or("The permissions field should have an 'actions' array")?,
    )?;

    Ok(Some(DomainPermissions { targets, actions }))
}

fn parse_entity(name: &str, fields_json: &serde_json::Value) -> Result<DomainEntity, String> {
    let fields_obj = fields_json
        .as_object()
        .ok_or(format!("Fields for entity '{}' should be an object", name))?;
    let fields = fields_obj
        .iter()
        .map(|(field_name, field_type_json)| {
            let field_type = field_type_json.as_str().ok_or(format!(
                "Field type for '{}' in entity '{}' should be a string",
                field_name, name
            ))?;
            Ok((field_name.clone(), field_type.to_string()))
        })
        .collect::<Result<HashMap<String, String>, String>>()?;
    Ok(DomainEntity {
        name: name.to_string(),
        fields,
    })
}

pub fn get_domains(json: &serde_json::Value) -> Result<Vec<CrateDomain>, String> {
    let domains = json
        .get("domains")
        .ok_or(format!("You need a domain field in your crate json"))?
        .as_object()
        .ok_or(format!("The domain field should be an object"))?;
    let entities_json = domains
        .get("entities")
        .ok_or(format!("You need an entities field in your domain json"))?
        .as_object()
        .ok_or(format!("The entities field should be an object"))?;
    let entities = entities_json
        .iter()
        .map(|(entity_name, fields_json)| parse_entity(entity_name, fields_json))
        .collect::<Result<Vec<DomainEntity>, String>>()?;
    let permissions = parse_permissions(domains)?;

    Ok(vec![CrateDomain {
        entities,
        permissions,
    }])
}
