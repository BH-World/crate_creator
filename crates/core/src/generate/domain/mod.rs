pub mod entity;
pub mod permission;

use self::{entity::get_entity_content, permission::get_permissions_content};
use crate::{
    error::CoreError,
    generate::{
        context::CreatedDomains,
        writer::{ensure_dir, write_file},
    },
    ir::{CrateDomain, DomainEntity, DomainPermissions},
};
use std::collections::HashMap;

fn domain_path(path: &str) -> String {
    format!("{}/src/domains", path)
}
fn domain_mod_file_path(path: &str) -> String {
    format!("{}/src/domains.rs", path)
}
fn permissions_file_path(path: &str) -> String {
    format!("{}/src/domains/permissions.rs", path)
}

fn generate_entity(
    path: &str,
    entity: &DomainEntity,
    created: &mut CreatedDomains,
) -> Result<(), CoreError> {
    let file_path = format!("{}/src/domains/{}.rs", path, entity.name.to_lowercase());
    let content = get_entity_content(entity, created);
    write_file(&file_path, &content)?;
    Ok(())
}

fn generate_permissions(
    path: &str,
    permissions: &DomainPermissions,
    created: &mut CreatedDomains,
) -> Result<(), CoreError> {
    let (content, perm_created) = get_permissions_content(permissions);
    created.permissions = Some(perm_created);
    write_file(&permissions_file_path(path), &content)?;
    Ok(())
}

fn generate_domain(
    path: &str,
    domain: &CrateDomain,
    created: &mut CreatedDomains,
) -> Result<(), CoreError> {
    for entity in &domain.entities {
        generate_entity(path, entity, created)?;
    }
    if let Some(perms) = &domain.permissions {
        generate_permissions(path, perms, created)?;
    }
    Ok(())
}

/// Generates the domains layer and returns the created domain artifacts.
pub fn generate_domains(
    _name: &str,
    path: &str,
    domains: Vec<CrateDomain>,
) -> Result<CreatedDomains, CoreError> {
    ensure_dir(&domain_path(path))?;
    let mut created = CreatedDomains {
        entities: HashMap::new(),
        permissions: None,
    };

    for domain in &domains {
        generate_domain(path, domain, &mut created)?;
    }

    let mut module_names: Vec<String> = created.entities.keys().map(|k| k.to_lowercase()).collect();
    if created.permissions.is_some() {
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
                .map(|m| format!("pub mod {};", m))
                .collect::<Vec<_>>()
                .join("\n"),
            module_names
                .iter()
                .map(|m| format!("pub use {}::*;", m))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    };
    write_file(&domain_mod_file_path(path), &domains_content)?;
    Ok(created)
}
