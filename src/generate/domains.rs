use std::collections::HashMap;

use crate::{
    generate::tools::{create_file, create_folder},
    parse::domains::{CrateDomain, DomainEntity, DomainPermissions},
};
use heck::ToUpperCamelCase;

#[derive(Debug)]
pub struct CreatedDomains {
    pub entities: HashMap<String, CreatedDomainEntity>,
    pub permissions: Option<CreatedDomainPermissions>,
}

#[derive(Debug, Clone)]
pub struct CreatedDomainEntity {
    pub name: String,
    pub fields: Vec<(String, String)>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CreatedDomainPermissions {
    pub target_enum_name: String,
    pub action_enum_name: String,
}

fn domain_path(path: &str) -> String {
    format!("{}/src/domains", path)
}

fn domain_mod_file_path(path: &str) -> String {
    format!("{}/src/domains.rs", path)
}

fn permissions_file_path(path: &str) -> String {
    format!("{}/src/domains/permissions.rs", path)
}

fn to_rust_variant(value: &str) -> String {
    value.to_upper_camel_case()
}

fn get_entity_content(entity: &DomainEntity, created_domains: &mut CreatedDomains) -> String {
    let mut ordered_fields = entity
        .fields
        .iter()
        .map(|(field_name, field_type)| (field_name.clone(), field_type.clone()))
        .collect::<Vec<(String, String)>>();
    ordered_fields.sort_by(|(field_a, _), (field_b, _)| {
        let priority = |field_name: &str| match field_name {
            "owner_id" => 0,
            "id" => 1,
            "name" => 2,
            _ => 3,
        };

        priority(field_a)
            .cmp(&priority(field_b))
            .then(field_a.cmp(field_b))
    });

    let mut methods = String::new();

    created_domains.entities.insert(
        entity.name.clone(),
        CreatedDomainEntity {
            name: entity.name.clone(),
            fields: ordered_fields.clone(),
        },
    );
    for (field, value) in &ordered_fields {
        let banned_fields = vec!["id", "name"];

        if banned_fields.contains(&field.as_str()) {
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
            "pub fn {}(&self) -> {} {{
        {}
    }}",
            field, return_type, return_expr
        ));
    }

    let mut imports = Vec::new();
    let mut content = format!(
        "#[derive(Debug, Clone, serde::Serialize)]
pub struct {} {{
    {}
}}

impl {} {{
    pub fn new({}) -> Self {{
        Self {{
            {}
        }}
    }}

    {}
}}",
        entity.name,
        ordered_fields
            .iter()
            .map(|(field_name, field_type)| format!("{}: {},", field_name, field_type))
            .collect::<Vec<String>>()
            .join("\n\t"),
        entity.name,
        ordered_fields
            .iter()
            .map(|(field_name, field_type)| format!("{}: {}", field_name, field_type))
            .collect::<Vec<String>>()
            .join(", "),
        ordered_fields
            .iter()
            .map(|(field_name, _)| format!("{}: {}", field_name, field_name))
            .collect::<Vec<String>>()
            .join(",\n\t\t\t"),
        methods
    );

    if entity.fields.get("id").is_some() {
        content += &format!(
            "\n\nimpl Entity for {} {{
    fn id(&self) -> EntityId {{
        self.id
    }}
}}",
            entity.name
        );
        imports.push("Entity");
        imports.push("EntityId");
    }
    if entity.fields.get("name").is_some() {
        content += &format!(
            "\n\nimpl NamedEntity for {} {{
    fn name(&self) -> &EntityName {{
        &self.name
    }}
}}",
            entity.name
        );
        imports.push("NamedEntity");
        imports.push("EntityName");
    }
    if entity.fields.values().any(|field_type| field_type == "UserId") {
        content = format!("use user::UserId;\n{}", content);
    }
    if !imports.is_empty() {
        content = format!("use common::{{{}}};\n\n{}", imports.join(", "), content);
    }
    content
}

fn get_permissions_content(permissions: &DomainPermissions) -> (String, CreatedDomainPermissions) {
    let target_enum_name = "DomainTargetPermission".to_string();
    let action_enum_name = "DomainActionPermission".to_string();

    let target_variants = permissions
        .targets
        .iter()
        .map(|target| format!("    {},", to_rust_variant(target)))
        .collect::<Vec<String>>()
        .join("\n");
    let target_as_str = permissions
        .targets
        .iter()
        .map(|target| {
            format!(
                "            {}::{} => \"{}\",",
                target_enum_name,
                to_rust_variant(target),
                target
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    let target_from_str = permissions
        .targets
        .iter()
        .map(|target| {
            format!(
                "            \"{}\" => Ok({}::{}),",
                target,
                target_enum_name,
                to_rust_variant(target)
            )
        })
        .collect::<Vec<String>>()
        .join("\n");

    let action_variants = permissions
        .actions
        .iter()
        .map(|action| format!("    {},", to_rust_variant(action)))
        .collect::<Vec<String>>()
        .join("\n");
    let action_as_str = permissions
        .actions
        .iter()
        .map(|action| {
            format!(
                "            {}::{} => \"{}\",",
                action_enum_name,
                to_rust_variant(action),
                action
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    let action_from_str = permissions
        .actions
        .iter()
        .map(|action| {
            format!(
                "            \"{}\" => Ok({}::{}),",
                action,
                action_enum_name,
                to_rust_variant(action)
            )
        })
        .collect::<Vec<String>>()
        .join("\n");

    let content = format!(
        "use user_permission::{{PermissionAction, PermissionTarget}};\n\n#[derive(Debug, Clone, PartialEq, Eq)]\npub enum {} {{\n{}\n}}\n\nimpl PermissionTarget for {} {{\n    fn as_str(&self) -> &str {{\n        match self {{\n{}\n        }}\n    }}\n\n    fn from_str(value: &str) -> Result<Self, String> {{\n        match value {{\n{}\n            _ => Err(format!(\"invalid domain target permission: {{}}\", value)),\n        }}\n    }}\n}}\n\n#[derive(Debug, Clone, PartialEq, Eq)]\npub enum {} {{\n{}\n}}\n\nimpl PermissionAction for {} {{\n    fn as_str(&self) -> &str {{\n        match self {{\n{}\n        }}\n    }}\n\n    fn from_str(value: &str) -> Result<Self, String> {{\n        match value {{\n{}\n            _ => Err(format!(\"invalid domain action permission: {{}}\", value)),\n        }}\n    }}\n}}\n",
        target_enum_name,
        target_variants,
        target_enum_name,
        target_as_str,
        target_from_str,
        action_enum_name,
        action_variants,
        action_enum_name,
        action_as_str,
        action_from_str,
    );

    (
        content,
        CreatedDomainPermissions {
            target_enum_name,
            action_enum_name,
        },
    )
}

fn generate_entity(
    _name: &String,
    path: &str,
    entity: &DomainEntity,
    created_domains: &mut CreatedDomains,
) -> Result<(), String> {
    let file = format!("{}.rs", entity.name.to_lowercase());
    let path = format!("{}/src/domains/{}", path, file);
    let content = get_entity_content(entity, created_domains);

    create_file(&path, &content)
}

fn generate_permissions(
    path: &str,
    permissions: &DomainPermissions,
    created_domains: &mut CreatedDomains,
) -> Result<(), String> {
    let (content, created) = get_permissions_content(permissions);
    created_domains.permissions = Some(created);
    create_file(&permissions_file_path(path), &content)
}

fn generate_domain(
    name: &String,
    path: &str,
    domain: &CrateDomain,
    created_domains: &mut CreatedDomains,
) -> Result<(), String> {
    domain
        .entities
        .iter()
        .try_for_each(|entity| generate_entity(name, path, entity, created_domains))?;

    if let Some(permissions) = &domain.permissions {
        generate_permissions(path, permissions, created_domains)?;
    }

    Ok(())
}

pub fn generate_domains(
    name: &String,
    path: &str,
    domains: Vec<CrateDomain>,
) -> Result<CreatedDomains, String> {
    create_folder(&domain_path(path))?;
    let mut created_domains = CreatedDomains {
        entities: HashMap::new(),
        permissions: None,
    };

    domains
        .iter()
        .map(|domain| generate_domain(name, path, domain, &mut created_domains))
        .collect::<Result<Vec<()>, String>>()?;

    let mut module_names = created_domains
        .entities
        .keys()
        .map(|entity_name| entity_name.to_lowercase())
        .collect::<Vec<String>>();
    if created_domains.permissions.is_some() {
        module_names.push("permissions".to_string());
    }
    module_names.sort();
    module_names.dedup();

    let domains_content = if module_names.is_empty() {
        String::new()
    } else {
        format!(
            "{}\n\n{}\n",
            module_names
                .iter()
                .map(|module_name| format!("pub mod {};", module_name))
                .collect::<Vec<String>>()
                .join("\n"),
            module_names
                .iter()
                .map(|module_name| format!("pub use {}::*;", module_name))
                .collect::<Vec<String>>()
                .join("\n")
        )
    };
    create_file(&domain_mod_file_path(path), &domains_content)?;

    Ok(created_domains)
}
