use crate::{generate::context::CreatedDomainPermissions, ir::DomainPermissions};
use heck::ToUpperCamelCase;

fn to_rust_variant(value: &str) -> String {
    value.to_upper_camel_case()
}

/// Generates the Rust content for the permissions file and the created permission metadata.
pub fn get_permissions_content(
    permissions: &DomainPermissions,
) -> (String, CreatedDomainPermissions) {
    let target_enum_name = "DomainTargetPermission".to_string();
    let action_enum_name = "DomainActionPermission".to_string();

    let target_variants = permissions
        .targets
        .iter()
        .map(|t| format!("    {},", to_rust_variant(t)))
        .collect::<Vec<_>>()
        .join("\n");
    let target_as_str = permissions
        .targets
        .iter()
        .map(|t| {
            format!(
                "            {}::{} => \"{}\",",
                target_enum_name,
                to_rust_variant(t),
                t
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let target_from_str = permissions
        .targets
        .iter()
        .map(|t| {
            format!(
                "            \"{}\" => Ok({}::{}),",
                t,
                target_enum_name,
                to_rust_variant(t)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let action_variants = permissions
        .actions
        .iter()
        .map(|a| format!("    {},", to_rust_variant(a)))
        .collect::<Vec<_>>()
        .join("\n");
    let action_as_str = permissions
        .actions
        .iter()
        .map(|a| {
            format!(
                "            {}::{} => \"{}\",",
                action_enum_name,
                to_rust_variant(a),
                a
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let action_from_str = permissions
        .actions
        .iter()
        .map(|a| {
            format!(
                "            \"{}\" => Ok({}::{}),",
                a,
                action_enum_name,
                to_rust_variant(a)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let content = format!(
        "use user_permission::{{PermissionAction, PermissionTarget}};\n\n\
        #[derive(Debug, Clone, PartialEq, Eq)]\npub enum {} {{\n{}\n}}\n\n\
        impl PermissionTarget for {} {{\n    fn as_str(&self) -> &str {{\n        match self {{\n{}\n        }}\n    }}\n\n    fn from_str(value: &str) -> Result<Self, String> {{\n        match value {{\n{}\n            _ => Err(format!(\"invalid domain target permission: {{}}\", value)),\n        }}\n    }}\n}}\n\n\
        #[derive(Debug, Clone, PartialEq, Eq)]\npub enum {} {{\n{}\n}}\n\n\
        impl PermissionAction for {} {{\n    fn as_str(&self) -> &str {{\n        match self {{\n{}\n        }}\n    }}\n\n    fn from_str(value: &str) -> Result<Self, String> {{\n        match value {{\n{}\n            _ => Err(format!(\"invalid domain action permission: {{}}\", value)),\n        }}\n    }}\n}}\n",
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
