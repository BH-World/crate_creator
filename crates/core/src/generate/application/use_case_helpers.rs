use crate::{
    generate::context::{CreatedDomainEntity, CreatedDomains},
    ir::{ApplicationNeeds, ApplicationUseCase, IOKind},
};
use heck::ToUpperCamelCase;

pub fn io_kind_to_string(kind: &IOKind) -> String {
    match kind {
        IOKind::Value(t) => t.clone(),
        IOKind::Option(t) => format!("Option<{}>", t),
    }
}

pub fn base_type(type_name: &str) -> &str {
    if type_name.starts_with("Option<") && type_name.ends_with('>') {
        &type_name[7..type_name.len() - 1]
    } else if type_name.starts_with("Vec<") && type_name.ends_with('>') {
        &type_name[4..type_name.len() - 1]
    } else {
        type_name
    }
}

pub fn is_primitive_domain_type(t: &str) -> bool {
    matches!(
        t,
        "String"
            | "str"
            | "bool"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "isize"
            | "f32"
            | "f64"
            | "EntityId"
            | "UserId"
            | "()"
    )
}

pub fn is_storage_candidate(t: &str) -> bool {
    !is_primitive_domain_type(t)
}

pub fn permission_need(uc: &ApplicationUseCase) -> Option<(&str, &str)> {
    uc.needs.iter().find_map(|n| match n {
        ApplicationNeeds::Permission(p) => Some((p.target.as_str(), p.action.as_str())),
        _ => None,
    })
}

pub fn storage_need(uc: &ApplicationUseCase) -> Option<&str> {
    uc.needs.iter().find_map(|n| match n {
        ApplicationNeeds::Storage(s) => Some(s.as_str()),
        _ => None,
    })
}

pub fn inferred_storage_need(uc: &ApplicationUseCase) -> Option<String> {
    if let Some(s) = storage_need(uc) {
        return Some(s.to_string());
    }
    let mut out: Vec<String> = uc
        .outputs
        .values()
        .map(io_kind_to_string)
        .map(|t| base_type(&t).to_string())
        .filter(|t| is_storage_candidate(t))
        .collect();
    if !out.is_empty() {
        out.sort();
        out.dedup();
        return out.into_iter().next();
    }
    let mut inp: Vec<String> = uc
        .inputs
        .values()
        .map(io_kind_to_string)
        .map(|t| base_type(&t).to_string())
        .filter(|t| is_storage_candidate(t))
        .collect();
    if !inp.is_empty() {
        inp.sort();
        inp.dedup();
        return inp.into_iter().next();
    }
    None
}

pub fn explicit_entity_id_input_name(uc: &ApplicationUseCase) -> Option<String> {
    let mut candidates: Vec<String> = uc
        .inputs
        .iter()
        .filter_map(|(name, kind)| {
            (base_type(&io_kind_to_string(kind)) == "EntityId").then_some(name.clone())
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    candidates.sort();
    if candidates.iter().any(|n| n == "id") {
        Some("id".to_string())
    } else {
        candidates.into_iter().next()
    }
}

pub fn collect_domain_imports(
    uc: &ApplicationUseCase,
    storage_entity: Option<&str>,
) -> Vec<String> {
    let mut imports: Vec<String> = uc
        .inputs
        .values()
        .chain(uc.outputs.values())
        .map(io_kind_to_string)
        .map(|t| base_type(&t).to_string())
        .filter(|t| !is_primitive_domain_type(t))
        .collect();
    if let Some(se) = storage_entity {
        let se = se.trim();
        if !se.is_empty() && !is_primitive_domain_type(se) {
            imports.push(se.to_string());
        }
    }
    imports.sort();
    imports.dedup();
    imports
}

pub fn describe_entity(entity: &CreatedDomainEntity) -> String {
    let fields = entity
        .fields
        .iter()
        .map(|(f, t)| format!("{}: {}", f, t))
        .collect::<Vec<_>>()
        .join(", ");
    let constructor = fields.clone();
    let mut methods = Vec::new();
    if entity.fields.iter().any(|(f, _)| f == "id") {
        methods.push("- id() is available through the Entity trait".to_string());
    }
    if entity.fields.iter().any(|(f, _)| f == "name") {
        methods.push("- name() is available through the NamedEntity trait".to_string());
    }
    for (f, t) in &entity.fields {
        if f != "id" && f != "name" {
            methods.push(format!("- {}() -> {}", f, t));
        }
    }
    format!(
        "Entity {}\nFields: {}\nConstructor: {}::new({})\nMethods:\n{}",
        entity.name,
        fields,
        entity.name,
        constructor,
        if methods.is_empty() {
            "- none".to_string()
        } else {
            methods.join("\n")
        }
    )
}

pub fn available_services(uc: &ApplicationUseCase) -> String {
    let mut services = Vec::new();
    if let Some(se) = storage_need(uc) {
        services.push(format!("- self.storage: Storage<{se}> with async methods save_one, find_one, find_many, list, update_one, delete"));
    }
    if let Some((target, action)) = permission_need(uc) {
        services.push(format!("- self.permission_service.check_permission(user, DomainTargetPermission::{}, DomainActionPermission::{})", target.to_upper_camel_case(), action.to_upper_camel_case()));
    }
    if services.is_empty() {
        "- no injected services".to_string()
    } else {
        services.join("\n")
    }
}

pub fn available_domain_structures(created: &CreatedDomains) -> String {
    if created.entities.is_empty() {
        return "- no domain entities available".to_string();
    }
    let mut entities: Vec<String> = created.entities.values().map(describe_entity).collect();
    entities.sort();
    entities
        .into_iter()
        .map(|e| format!("- {}", e.replace('\n', "\n  ")))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_io_entries(entries: &std::collections::HashMap<String, IOKind>) -> String {
    let mut v: Vec<_> = entries.iter().collect();
    v.sort_by(|(a, _), (b, _)| a.cmp(b));
    if v.is_empty() {
        return "- none".to_string();
    }
    v.into_iter()
        .map(|(n, k)| format!("- {}: {}", n, io_kind_to_string(k)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_needs(uc: &ApplicationUseCase) -> String {
    if uc.needs.is_empty() {
        return "- none".to_string();
    }
    uc.needs
        .iter()
        .map(|n| match n {
            ApplicationNeeds::Permission(p) => {
                format!("- permission target={} action={}", p.target, p.action)
            }
            ApplicationNeeds::Storage(s) => format!("- storage entity={}", s),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn sanitize_ai_logic(generated: &str) -> Option<String> {
    let trimmed = generated.trim();
    if trimmed.is_empty() {
        return None;
    }
    let looks_like_echo = [
        "You generate Rust code",
        "Function to implement:",
        "Mission:",
        "Constraints:",
        "Skeleton:",
    ]
    .iter()
    .any(|m| trimmed.contains(m));
    if looks_like_echo {
        return None;
    }
    let without_fences = if trimmed.starts_with("```") {
        let mut lines = trimmed.lines();
        let _ = lines.next();
        let mut body: Vec<&str> = lines.collect();
        if body.last().map(|l| l.trim()) == Some("```") {
            body.pop();
        }
        body.join("\n").trim().to_string()
    } else {
        trimmed.to_string()
    };
    if without_fences.trim().is_empty() {
        None
    } else {
        Some(without_fences)
    }
}

pub fn indent_block(block: &str, indent: &str) -> String {
    block
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("{}{}", indent, line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
