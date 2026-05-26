use crate::{
    generate::context::{CreatedDomainEntity, CreatedDomains},
    ir::DomainEntity,
};

/// Generates the Rust content for a domain entity file and records it in `created`.
pub fn get_entity_content(entity: &DomainEntity, created: &mut CreatedDomains) -> String {
    let mut ordered_fields: Vec<(String, String)> = entity
        .fields
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    ordered_fields.sort_by(|(a, _), (b, _)| {
        let priority = |f: &str| match f {
            "owner_id" => 0,
            "id" => 1,
            "name" => 2,
            _ => 3,
        };
        priority(a).cmp(&priority(b)).then(a.cmp(b))
    });

    created.entities.insert(
        entity.name.clone(),
        CreatedDomainEntity {
            name: entity.name.clone(),
            fields: ordered_fields.clone(),
        },
    );

    let mut methods = String::new();
    let banned = ["id", "name"];
    for (field, value) in &ordered_fields {
        if banned.contains(&field.as_str()) {
            continue;
        }
        let return_type = if value == "String" {
            "&str".to_string()
        } else if value.starts_with("Option<") && value.ends_with('>') {
            let inner = &value[7..value.len() - 1];
            if inner == "String" {
                "Option<&str>".to_string()
            } else {
                value.clone()
            }
        } else {
            value.clone()
        };
        let return_expr = if value == "String" {
            format!("&self.{}", field)
        } else if value.starts_with("Option<") && value.ends_with('>') {
            let inner = &value[7..value.len() - 1];
            if inner == "String" {
                format!("self.{}.as_deref()", field)
            } else {
                format!("self.{}", field)
            }
        } else {
            format!("self.{}", field)
        };
        methods.push_str(&format!(
            "pub fn {}(&self) -> {} {{\n        {}\n    }}",
            field, return_type, return_expr
        ));
    }

    let mut imports = Vec::new();
    let mut content = format!(
        "#[derive(Debug, Clone, serde::Serialize)]\npub struct {} {{\n    {}\n}}\n\nimpl {} {{\n    pub fn new({}) -> Self {{\n        Self {{\n            {}\n        }}\n    }}\n\n    {}\n}}",
        entity.name,
        ordered_fields
            .iter()
            .map(|(f, t)| format!("{}: {},", f, t))
            .collect::<Vec<_>>()
            .join("\n\t"),
        entity.name,
        ordered_fields
            .iter()
            .map(|(f, t)| format!("{}: {}", f, t))
            .collect::<Vec<_>>()
            .join(", "),
        ordered_fields
            .iter()
            .map(|(f, _)| format!("{}: {}", f, f))
            .collect::<Vec<_>>()
            .join(",\n\t\t\t"),
        methods
    );

    if entity.fields.contains_key("id") {
        content += &format!(
            "\n\nimpl Entity for {} {{\n    fn id(&self) -> EntityId {{\n        self.id\n    }}\n}}",
            entity.name
        );
        imports.extend_from_slice(&["Entity", "EntityId"]);
    }
    if entity.fields.contains_key("name") {
        content += &format!(
            "\n\nimpl NamedEntity for {} {{\n    fn name(&self) -> &EntityName {{\n        &self.name\n    }}\n}}",
            entity.name
        );
        imports.extend_from_slice(&["NamedEntity", "EntityName"]);
    }
    if entity.fields.values().any(|t| t == "UserId") {
        content = format!("use user::UserId;\n{}", content);
    }
    if !imports.is_empty() {
        content = format!("use common::{{{}}};\n\n{}", imports.join(", "), content);
    }
    content
}
