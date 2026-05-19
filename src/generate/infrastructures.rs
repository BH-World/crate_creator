use heck::ToSnakeCase;
use std::collections::HashMap;

use crate::{
    generate::{
        domains::{CreatedDomainEntity, CreatedDomains},
        tools::{create_file, create_folder, render_module_exports},
    },
    parse::infrastructures::{CrateInfrastructure, PsqlEntity, PsqlStorage, StorageKind},
};

fn infrastructures_folder_path(path: &str) -> String {
    format!("{}/src/infrastructures", path)
}

fn infrastructures_file_path(path: &str) -> String {
    format!("{}/src/infrastructures.rs", path)
}

fn storage_folder_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage", path)
}

fn storage_file_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage.rs", path)
}

fn storage_psql_folder_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage/psql", path)
}

fn storage_psql_file_path(path: &str) -> String {
    format!("{}/src/infrastructures/storage/psql.rs", path)
}

fn storage_psql_entity_file_path(path: &str, entity: &str) -> String {
    format!(
        "{}/src/infrastructures/storage/psql/{}.rs",
        path,
        entity.to_snake_case()
    )
}

fn psql_entity_storage_struct_name(entity_name: &str) -> String {
    format!("Postgres{}Storage", entity_name)
}

fn table_name_for_entity(entity_name: &str) -> String {
    format!("{}s", entity_name.to_snake_case())
}

fn rust_type_from_storage_type(storage_type: &str) -> String {
    match storage_type {
        "Primary" => "i64".to_string(),
        "EntityId" => "i64".to_string(),
        "UserId" => "i64".to_string(),
        "String" => "String".to_string(),
        "i32" => "i32".to_string(),
        "u32" => "u32".to_string(),
        "i64" => "i64".to_string(),
        "u64" => "u64".to_string(),
        "bool" => "bool".to_string(),
        "f32" => "f32".to_string(),
        "f64" => "f64".to_string(),
        _ => "String".to_string(),
    }
}

fn field_value_access_expression(field_name: &str) -> String {
    match field_name {
        "id" => "data.id()".to_string(),
        "name" => "data.name()".to_string(),
        _ => format!("data.{}()", field_name),
    }
}

fn render_entity_storage_file(entity: &PsqlEntity, domain_entity: &CreatedDomainEntity) -> String {
    let struct_name = psql_entity_storage_struct_name(&entity.name);
    let row_struct_name = format!("{}Row", entity.name);
    let row_mapper_name = format!("row_to_{}", entity.name.to_snake_case());
    let table_name = table_name_for_entity(&entity.name);

    let select_columns = entity
        .fields
        .iter()
        .map(|(field_name, _)| field_name.clone())
        .collect::<Vec<String>>();

    let insert_fields = entity
        .fields
        .iter()
        .filter(|(_, field_type)| field_type != "Primary")
        .map(|(field_name, _)| field_name.clone())
        .collect::<Vec<String>>();

    let update_fields = entity
        .fields
        .iter()
        .filter(|(field_name, field_type)| field_type != "Primary" && field_name != "id")
        .map(|(field_name, _)| field_name.clone())
        .collect::<Vec<String>>();

    let storage_fields_by_name = entity
        .fields
        .iter()
        .map(|(field_name, field_type)| (field_name.as_str(), field_type.as_str()))
        .collect::<HashMap<&str, &str>>();

    let row_fields = entity
        .fields
        .iter()
        .map(|(field_name, field_type)| {
            format!("    {}: {},", field_name, rust_type_from_storage_type(field_type))
        })
        .collect::<Vec<String>>()
        .join("\n");

    let ctor_args = if domain_entity.fields.is_empty() {
        entity
            .fields
            .iter()
            .map(|(field_name, _)| format!("row.{}", field_name))
            .collect::<Vec<String>>()
            .join(", ")
    } else {
        domain_entity
            .fields
            .iter()
            .map(|(field_name, field_type)| {
                if field_type == "EntityId"
                    && storage_fields_by_name
                        .get(field_name.as_str())
                        .map(|storage_type| *storage_type == "Primary")
                        .unwrap_or(false)
                {
                    format!("row.{} as EntityId", field_name)
                } else {
                    format!("row.{}", field_name)
                }
            })
            .collect::<Vec<String>>()
            .join(", ")
    };

    let query_select_all = format!(
        "SELECT {} FROM {}",
        select_columns.join(", "),
        table_name
    );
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
        let insert_columns = insert_fields.join(", ");
        let insert_values = insert_fields
            .iter()
            .enumerate()
            .map(|(index, _)| format!("${}", index + 1))
            .collect::<Vec<String>>()
            .join(", ");
        format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING {}",
            table_name,
            insert_columns,
            insert_values,
            select_columns.join(", ")
        )
    };

    let query_update = if update_fields.is_empty() {
        String::new()
    } else {
        let update_set_clause = update_fields
            .iter()
            .enumerate()
            .map(|(index, field_name)| format!("{} = ${}", field_name, index + 1))
            .collect::<Vec<String>>()
            .join(", ");
        format!(
            "UPDATE {} SET {} WHERE id = ${} RETURNING {}",
            table_name,
            update_set_clause,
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
        let bind_lines = insert_fields
            .iter()
            .map(|field_name| format!("            .bind({})", field_value_access_expression(field_name)))
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            "        let row = sqlx::query_as::<_, {}>(\"{}\")\n{}\n            .fetch_one(self.db.pool())\n            .await\n            .map_err(|e| e.to_string())?;\n\n        {}(row)",
            row_struct_name, query_insert, bind_lines, row_mapper_name
        )
    };

    let update_one_body = if update_fields.is_empty() {
        "        Err(\"update_one is not available when the entity has no updatable fields\".to_string())"
            .to_string()
    } else {
        let bind_lines = update_fields
            .iter()
            .map(|field_name| format!("            .bind({})", field_value_access_expression(field_name)))
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            "        let row = sqlx::query_as::<_, {}>(\"{}\")\n{}\n            .bind(i64::from(id))\n            .fetch_optional(self.db.pool())\n            .await\n            .map_err(|e| e.to_string())?;\n\n        match row {{\n            Some(row) => {}(row),\n            None => Err(\"record not found\".to_string()),\n        }}",
            row_struct_name, query_update, bind_lines, row_mapper_name
        )
    };

    let mut traits_to_import = Vec::new();
    if entity.fields.iter().any(|(name, _)| name == "id") {
        traits_to_import.push("Entity");
    }
    if entity.fields.iter().any(|(name, _)| name == "name") {
        traits_to_import.push("NamedEntity");
    }

    let trait_import_line = if traits_to_import.is_empty() {
        String::new()
    } else {
        format!("use common::{{{}}};\n", traits_to_import.join(", "))
    };

    let mut type_imports = Vec::new();
    if domain_entity
        .fields
        .iter()
        .any(|(_, field_type)| field_type == "EntityId")
    {
        type_imports.push("use common::EntityId;".to_string());
    }
    if domain_entity
        .fields
        .iter()
        .any(|(_, field_type)| field_type == "UserId")
    {
        type_imports.push("use user::UserId;".to_string());
    }
    let type_import_line = if type_imports.is_empty() {
        String::new()
    } else {
        format!("{}\n", type_imports.join("\n"))
    };

    let template = r#"use crate::domains::__ENTITY__;
use common::{SQLConnector, Storage, StorageListQuery, StoragePredicateOperator};
__TYPE_IMPORT__
__TRAIT_IMPORT__use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
struct __ROW_STRUCT__ {
__ROW_FIELDS__
}

fn __ROW_MAPPER__(row: __ROW_STRUCT__) -> Result<__ENTITY__, String> {
    Ok(__ENTITY__::new(__CTOR_ARGS__))
}

fn to_sql_operator(operator: &StoragePredicateOperator) -> &'static str {
    match operator {
        StoragePredicateOperator::Eq => "=",
        StoragePredicateOperator::NotEq => "!=",
        StoragePredicateOperator::Like => "LIKE",
        StoragePredicateOperator::ILike => "ILIKE",
        StoragePredicateOperator::Gt => ">",
        StoragePredicateOperator::Gte => ">=",
        StoragePredicateOperator::Lt => "<",
        StoragePredicateOperator::Lte => "<=",
    }
}

#[derive(Clone)]
pub struct __STRUCT__ {
    db: SQLConnector,
}

impl __STRUCT__ {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<__ENTITY__> for __STRUCT__ {
    async fn save_one(&self, data: __ENTITY__) -> Result<__ENTITY__, String> {
__SAVE_ONE_BODY__
    }

    async fn save_many(&self, data: Vec<__ENTITY__>) -> Result<Vec<__ENTITY__>, String> {
        let mut saved = Vec::with_capacity(data.len());
        for item in data {
            saved.push(self.save_one(item).await?);
        }
        Ok(saved)
    }

    async fn find_one(&self, id: u32) -> Result<Option<__ENTITY__>, String> {
        let row = sqlx::query_as::<_, __ROW_STRUCT__>("__QUERY_SELECT_BY_ID__")
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(__ROW_MAPPER__).transpose()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<__ENTITY__>, String> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let db_ids = ids.into_iter().map(i64::from).collect::<Vec<i64>>();
        let rows = sqlx::query_as::<_, __ROW_STRUCT__>("__QUERY_SELECT_MANY__")
            .bind(&db_ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(__ROW_MAPPER__).collect()
    }

    async fn list(&self, query: StorageListQuery) -> Result<Vec<__ENTITY__>, String> {
        let mut sql = String::from("__QUERY_SELECT_ALL__");

        if !query.predicates.is_empty() {
            sql.push_str(" WHERE ");
            for (index, predicate) in query.predicates.iter().enumerate() {
                if index > 0 {
                    sql.push_str(" AND ");
                }
                sql.push_str(&format!(
                    "{} {} ${}",
                    predicate.field,
                    to_sql_operator(&predicate.operator),
                    index + 1
                ));
            }
        }

        let limit_index = query.predicates.len() + 1;
        let offset_index = query.predicates.len() + 2;
        sql.push_str(&format!(" ORDER BY id LIMIT ${} OFFSET ${}", limit_index, offset_index));

        let mut sql_query = sqlx::query_as::<_, __ROW_STRUCT__>(&sql);
        for predicate in &query.predicates {
            sql_query = sql_query.bind(&predicate.value);
        }
        sql_query = sql_query.bind(query.limit).bind(query.offset);

        let rows = sql_query
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(__ROW_MAPPER__).collect()
    }

    async fn update_one(&self, id: u32, data: __ENTITY__) -> Result<__ENTITY__, String> {
__UPDATE_ONE_BODY__
    }

    async fn delete(&self, id: u32) -> Result<__ENTITY__, String> {
        let row = sqlx::query_as::<_, __ROW_STRUCT__>("__QUERY_DELETE_BY_ID__")
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => __ROW_MAPPER__(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<__ENTITY__>, String> {
        let mut deleted = Vec::with_capacity(ids.len());
        for id in ids {
            deleted.push(self.delete(id).await?);
        }
        Ok(deleted)
    }
}
"#;

    template
        .replace("__ENTITY__", &entity.name)
        .replace("__TYPE_IMPORT__", &type_import_line)
        .replace("__TRAIT_IMPORT__", &trait_import_line)
        .replace("__ROW_STRUCT__", &row_struct_name)
        .replace("__ROW_FIELDS__", &row_fields)
        .replace("__ROW_MAPPER__", &row_mapper_name)
        .replace("__CTOR_ARGS__", &ctor_args)
        .replace("__STRUCT__", &struct_name)
        .replace("__SAVE_ONE_BODY__", &save_one_body)
        .replace("__UPDATE_ONE_BODY__", &update_one_body)
        .replace("__QUERY_SELECT_BY_ID__", &query_select_by_id)
        .replace("__QUERY_SELECT_MANY__", &query_select_many)
        .replace("__QUERY_SELECT_ALL__", &query_select_all)
        .replace("__QUERY_DELETE_BY_ID__", &query_delete_by_id)
}

fn generate_psql_storage(
    path: &str,
    psql: &PsqlStorage,
    created_domains: &CreatedDomains,
) -> Result<(), String> {
    create_folder(&storage_psql_folder_path(path))?;

    let mut module_names = Vec::new();

    for entity in &psql.entities {
        let domain_entity = created_domains
            .entities
            .get(&entity.name)
            .ok_or_else(|| {
                format!(
                    "Infrastructure entity '{}' is not declared in generated domains",
                    entity.name
                )
            })?;

        let module_name = entity.name.to_snake_case();
        create_file(
            &storage_psql_entity_file_path(path, &entity.name),
            &render_entity_storage_file(entity, domain_entity),
        )?;
        module_names.push(module_name);
    }

    create_file(
        &storage_psql_file_path(path),
        &render_module_exports(&module_names),
    )
}

fn generate_infrastructure(
    path: &str,
    infrastructure: &CrateInfrastructure,
    created_domains: &CreatedDomains,
    root_modules: &mut Vec<String>,
) -> Result<(), String> {
    create_folder(&storage_folder_path(path))?;

    for storage in &infrastructure.storages {
        match storage {
            StorageKind::Psql(psql) => {
                generate_psql_storage(path, psql, created_domains)?;
                root_modules.push("storage".to_string());
            }
        }
    }

    create_file(&storage_file_path(path), "pub mod psql;\n\npub use psql::*;\n")?;
    Ok(())
}

pub fn generate_infrastructures(
    _name: &str,
    path: &str,
    infrastructures: Vec<CrateInfrastructure>,
    created_domains: &CreatedDomains,
) -> Result<(), String> {
    create_folder(&infrastructures_folder_path(path))?;

    let mut root_modules = Vec::new();

    for infrastructure in &infrastructures {
        generate_infrastructure(path, infrastructure, created_domains, &mut root_modules)?;
    }

    create_file(
        &infrastructures_file_path(path),
        &render_module_exports(&root_modules),
    )
}
