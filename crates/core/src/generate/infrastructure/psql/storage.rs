use crate::{
    error::{CoreError, GenerateError},
    generate::{context::CreatedDomainEntity, writer::apply_template},
    ir::PsqlEntity,
};
use heck::ToSnakeCase;
use std::collections::HashMap;

fn rust_type_from_storage_type(storage_type: &str) -> String {
    if storage_type.starts_with("Option<") && storage_type.ends_with('>') {
        let inner = &storage_type[7..storage_type.len() - 1];
        return format!("Option<{}>", rust_type_from_storage_type(inner));
    }
    match storage_type {
        "Primary" => "EntityId".to_string(),
        "EntityId" => "EntityId".to_string(),
        "UserId" => "UserId".to_string(),
        other => other.to_string(),
    }
}

fn field_bind_expression(field_name: &str) -> String {
    match field_name {
        "id" => "data.id()".to_string(),
        "name" => "data.name()".to_string(),
        _ => format!("data.{}()", field_name),
    }
}

/// Validates that storage field types match domain field types.
pub fn validate_storage_domain_compatibility(
    entity: &PsqlEntity,
    domain: &CreatedDomainEntity,
) -> Result<(), CoreError> {
    let mut errors = Vec::new();
    for (storage_field, storage_type) in &entity.fields {
        match domain.fields.iter().find(|(n, _)| n == storage_field) {
            None => errors.push(format!(
                "Field '{}' in storage '{}' is missing in domain.",
                storage_field, entity.name
            )),
            Some((_, domain_type)) => {
                let storage_rust = rust_type_from_storage_type(storage_type);
                let dom_is_opt = domain_type.starts_with("Option<") && domain_type.ends_with('>');
                let sto_is_opt = storage_rust.starts_with("Option<") && storage_rust.ends_with('>');
                let dom_inner = if dom_is_opt {
                    &domain_type[7..domain_type.len() - 1]
                } else {
                    domain_type.as_str()
                };
                let sto_inner = if sto_is_opt {
                    &storage_rust[7..storage_rust.len() - 1]
                } else {
                    storage_rust.as_str()
                };
                if dom_is_opt != sto_is_opt || dom_inner != sto_inner {
                    errors.push(format!(
                        "Type mismatch for '{}.{}': domain '{}', storage '{}'.",
                        entity.name, storage_field, domain_type, storage_rust
                    ));
                }
            }
        }
    }
    if !errors.is_empty() {
        return Err(CoreError::Generate(GenerateError::Template {
            template: format!("psql_storage:{}", entity.name),
            reason: errors.join("\n"),
        }));
    }
    Ok(())
}

/// Renders the Rust source for a PostgreSQL entity storage implementation.
pub fn render_entity_storage_file(entity: &PsqlEntity, domain: &CreatedDomainEntity) -> String {
    let struct_name = format!("Postgres{}Storage", entity.name);
    let row_struct_name = format!("{}Row", entity.name);
    let row_mapper_name = format!("row_to_{}", entity.name.to_snake_case());
    let table_name = format!("{}s", entity.name.to_snake_case());

    let select_columns: Vec<String> = entity.fields.iter().map(|(f, _)| f.clone()).collect();
    let insert_fields: Vec<String> = entity
        .fields
        .iter()
        .filter(|(_, t)| t != "Primary")
        .map(|(f, _)| f.clone())
        .collect();
    let update_fields: Vec<String> = entity
        .fields
        .iter()
        .filter(|(f, t)| t != "Primary" && f != "id")
        .map(|(f, _)| f.clone())
        .collect();

    let _storage_fields_by_name: HashMap<&str, &str> = entity
        .fields
        .iter()
        .map(|(f, t)| (f.as_str(), t.as_str()))
        .collect();
    let _domain_fields_by_name: HashMap<&str, &str> = domain
        .fields
        .iter()
        .map(|(f, t)| (f.as_str(), t.as_str()))
        .collect();

    let row_fields = entity
        .fields
        .iter()
        .map(|(f, t)| format!("    {}: {},", f, rust_type_from_storage_type(t)))
        .collect::<Vec<_>>()
        .join("\n");
    let ctor_args = if domain.fields.is_empty() {
        entity
            .fields
            .iter()
            .map(|(f, _)| format!("row.{}", f))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        domain
            .fields
            .iter()
            .map(|(f, _)| format!("row.{}", f))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let query_select_all = format!("SELECT {} FROM {}", select_columns.join(", "), table_name);
    let query_select_by_id = format!(
        "SELECT {} FROM {} WHERE id = $1",
        select_columns.join(", "),
        table_name
    );
    let query_select_many = format!(
        "SELECT {} FROM {} WHERE id = ANY($1) ORDER BY id",
        select_columns.join(", "),
        table_name
    );
    let query_delete_by_id = format!(
        "DELETE FROM {} WHERE id = $1 RETURNING {}",
        table_name,
        select_columns.join(", ")
    );

    let query_insert = if insert_fields.is_empty() {
        format!(
            "INSERT INTO {} DEFAULT VALUES RETURNING {}",
            table_name,
            select_columns.join(", ")
        )
    } else {
        let values = insert_fields
            .iter()
            .enumerate()
            .map(|(i, _)| format!("${}", i + 1))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING {}",
            table_name,
            insert_fields.join(", "),
            values,
            select_columns.join(", ")
        )
    };
    let query_update = if update_fields.is_empty() {
        String::new()
    } else {
        let set_clause = update_fields
            .iter()
            .enumerate()
            .map(|(i, f)| format!("{} = ${}", f, i + 1))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "UPDATE {} SET {} WHERE id = ${} RETURNING {}",
            table_name,
            set_clause,
            update_fields.len() + 1,
            select_columns.join(", ")
        )
    };

    let save_one_body = if insert_fields.is_empty() {
        format!(
            "        let row = sqlx::query_as::<_, {}>(\"{}\")\n            .fetch_one(self.db.pool())\n            .await\n            .map_err(|e| e.to_string())?;\n\n        {}(row)",
            row_struct_name, query_insert, row_mapper_name
        )
    } else {
        let binds = insert_fields
            .iter()
            .map(|f| format!("            .bind({})", field_bind_expression(f)))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "        let row = sqlx::query_as::<_, {}>(\"{}\")\n{}\n            .fetch_one(self.db.pool())\n            .await\n            .map_err(|e| e.to_string())?;\n\n        {}(row)",
            row_struct_name, query_insert, binds, row_mapper_name
        )
    };

    let update_one_body = if update_fields.is_empty() {
        "        Err(\"update_one is not available when the entity has no updatable fields\".to_string())".to_string()
    } else {
        let binds = update_fields
            .iter()
            .map(|f| format!("            .bind({})", field_bind_expression(f)))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "        let row = sqlx::query_as::<_, {}>(\"{}\")\n{}\n            .bind(i64::from(id))\n            .fetch_optional(self.db.pool())\n            .await\n            .map_err(|e| e.to_string())?;\n\n        match row {{\n            Some(row) => {}(row),\n            None => Err(\"record not found\".to_string()),\n        }}",
            row_struct_name, query_update, binds, row_mapper_name
        )
    };

    let mut trait_imports = Vec::new();
    if entity.fields.iter().any(|(n, _)| n == "id") {
        trait_imports.push("Entity");
    }
    if entity.fields.iter().any(|(n, _)| n == "name") {
        trait_imports.push("NamedEntity");
    }
    let trait_import_line = if trait_imports.is_empty() {
        String::new()
    } else {
        format!("use common::{{{}}};\n", trait_imports.join(", "))
    };

    let mut type_imports = Vec::new();
    if domain
        .fields
        .iter()
        .any(|(_, t)| t == "EntityId" || t.contains("EntityId"))
    {
        type_imports.push("use common::EntityId;".to_string());
    }
    if domain
        .fields
        .iter()
        .any(|(_, t)| t == "UserId" || t.contains("UserId"))
    {
        type_imports.push("use user::UserId;".to_string());
    }
    let type_import_line = if type_imports.is_empty() {
        String::new()
    } else {
        format!("{}\n", type_imports.join("\n"))
    };

    apply_template(
        include_str!("../../templates/infrastructures_storage_psql.txt"),
        &[
            ("__ENTITY__", &entity.name),
            ("__TYPE_IMPORT__", &type_import_line),
            ("__TRAIT_IMPORT__", &trait_import_line),
            ("__ROW_STRUCT__", &row_struct_name),
            ("__ROW_FIELDS__", &row_fields),
            ("__ROW_MAPPER__", &row_mapper_name),
            ("__CTOR_ARGS__", &ctor_args),
            ("__STRUCT__", &struct_name),
            ("__SAVE_ONE_BODY__", &save_one_body),
            ("__UPDATE_ONE_BODY__", &update_one_body),
            ("__QUERY_SELECT_BY_ID__", &query_select_by_id),
            ("__QUERY_SELECT_MANY__", &query_select_many),
            ("__QUERY_SELECT_ALL__", &query_select_all),
            ("__QUERY_DELETE_BY_ID__", &query_delete_by_id),
        ],
    )
}
