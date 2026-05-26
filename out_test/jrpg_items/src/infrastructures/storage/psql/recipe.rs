#![allow(unused_imports)]
use crate::domains::Recipe;
use common::EntityId;
use common::{SQLConnector, Storage, StorageListQuery, StoragePredicateOperator};

use common::{Entity, NamedEntity};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
struct RecipeRow {
    id: EntityId,
    name: String,
    output_item_id: EntityId,
    output_quantity: i64,
    station: String,
}

fn row_to_recipe(row: RecipeRow) -> Result<Recipe, String> {
    Ok(Recipe::new(
        row.id,
        row.name,
        row.output_item_id,
        row.output_quantity,
        row.station,
    ))
}

#[derive(Clone)]
pub struct PostgresRecipeStorage {
    db: SQLConnector,
}

impl PostgresRecipeStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<Recipe> for PostgresRecipeStorage {
    async fn save_one(&self, data: Recipe) -> Result<Recipe, String> {
        eprintln!("[storage::PostgresRecipeStorage] save_one called");
        let row = sqlx::query_as::<_, RecipeRow>("INSERT INTO recipes (name, output_item_id, output_quantity, station) VALUES ($1, $2, $3, $4) RETURNING id, name, output_item_id, output_quantity, station")
            .bind(data.name())
            .bind(data.output_item_id())
            .bind(data.output_quantity())
            .bind(data.station())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row_to_recipe(row)
    }

    async fn save_many(&self, data: Vec<Recipe>) -> Result<Vec<Recipe>, String> {
        let mut saved = Vec::with_capacity(data.len());
        for item in data {
            saved.push(self.save_one(item).await?);
        }
        Ok(saved)
    }

    async fn find_one(&self, id: EntityId) -> Result<Option<Recipe>, String> {
        eprintln!("[storage::PostgresRecipeStorage] find_one id={}", id);
        let row = sqlx::query_as::<_, RecipeRow>(
            "SELECT id, name, output_item_id, output_quantity, station FROM recipes WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(row_to_recipe).transpose()
    }

    async fn find_many(&self, ids: Vec<EntityId>) -> Result<Vec<Recipe>, String> {
        eprintln!(
            "[storage::PostgresRecipeStorage] find_many ids_count={}",
            ids.len()
        );
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let rows = sqlx::query_as::<_, RecipeRow>("SELECT id, name, output_item_id, output_quantity, station FROM recipes WHERE id = ANY($1) ORDER BY id")
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_recipe).collect()
    }

    async fn list(&self, query: StorageListQuery) -> Result<Vec<Recipe>, String> {
        eprintln!(
            "[storage::PostgresRecipeStorage] list limit={} offset={} predicates={}",
            query.limit,
            query.offset,
            query.predicates.len()
        );
        let mut sql =
            String::from("SELECT id, name, output_item_id, output_quantity, station FROM recipes");

        if !query.predicates.is_empty() {
            sql.push_str(" WHERE ");
            for (index, predicate) in query.predicates.iter().enumerate() {
                if index > 0 {
                    sql.push_str(" AND ");
                }
                sql.push_str(&format!(
                    "{} {} ${}",
                    predicate.field,
                    &predicate.operator.to_string(),
                    index + 1
                ));
            }
        }

        let limit_index = query.predicates.len() + 1;
        let offset_index = query.predicates.len() + 2;
        sql.push_str(&format!(
            " ORDER BY id LIMIT ${} OFFSET ${}",
            limit_index, offset_index
        ));

        let mut sql_query = sqlx::query_as::<_, RecipeRow>(&sql);
        for predicate in &query.predicates {
            sql_query = sql_query.bind(&predicate.value);
        }
        sql_query = sql_query.bind(query.limit).bind(query.offset);

        let rows = sql_query
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_recipe).collect()
    }

    async fn update_one(&self, id: EntityId, data: Recipe) -> Result<Recipe, String> {
        eprintln!("[storage::PostgresRecipeStorage] update_one id={}", id);
        let row = sqlx::query_as::<_, RecipeRow>("UPDATE recipes SET name = $1, output_item_id = $2, output_quantity = $3, station = $4 WHERE id = $5 RETURNING id, name, output_item_id, output_quantity, station")
            .bind(data.name())
            .bind(data.output_item_id())
            .bind(data.output_quantity())
            .bind(data.station())
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_recipe(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete(&self, id: EntityId) -> Result<Recipe, String> {
        eprintln!("[storage::PostgresRecipeStorage] delete id={}", id);
        let row = sqlx::query_as::<_, RecipeRow>("DELETE FROM recipes WHERE id = $1 RETURNING id, name, output_item_id, output_quantity, station")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_recipe(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete_many(&self, ids: Vec<EntityId>) -> Result<Vec<Recipe>, String> {
        let rows = sqlx::query_as::<_, RecipeRow>("DELETE FROM recipes WHERE id = $1 RETURNING id, name, output_item_id, output_quantity, station")
            .bind(ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;
        rows.into_iter().map(row_to_recipe).collect()
    }
}
