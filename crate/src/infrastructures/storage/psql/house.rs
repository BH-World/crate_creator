use crate::domains::House;
use common::{SQLConnector, Storage, StorageListQuery, StoragePredicateOperator};
use common::EntityId;
use user::UserId;

use common::{Entity, NamedEntity};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
struct HouseRow {
    id: i64,
    name: String,
    owner_id: i64,
}

fn row_to_house(row: HouseRow) -> Result<House, String> {
    Ok(House::new(row.owner_id, row.id as EntityId, row.name))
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
pub struct PostgresHouseStorage {
    db: SQLConnector,
}

impl PostgresHouseStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<House> for PostgresHouseStorage {
    async fn save_one(&self, data: House) -> Result<House, String> {
        let row = sqlx::query_as::<_, HouseRow>("INSERT INTO houses (name, owner_id) VALUES ($1, $2) RETURNING id, name, owner_id")
            .bind(data.name())
            .bind(data.owner_id())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row_to_house(row)
    }

    async fn save_many(&self, data: Vec<House>) -> Result<Vec<House>, String> {
        let mut saved = Vec::with_capacity(data.len());
        for item in data {
            saved.push(self.save_one(item).await?);
        }
        Ok(saved)
    }

    async fn find_one(&self, id: u32) -> Result<Option<House>, String> {
        let row = sqlx::query_as::<_, HouseRow>("SELECT id, name, owner_id FROM houses WHERE id = $1")
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(row_to_house).transpose()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<House>, String> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let db_ids = ids.into_iter().map(i64::from).collect::<Vec<i64>>();
        let rows = sqlx::query_as::<_, HouseRow>("SELECT id, name, owner_id FROM houses WHERE id = ANY($1) ORDER BY id")
            .bind(&db_ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_house).collect()
    }

    async fn list(&self, query: StorageListQuery) -> Result<Vec<House>, String> {
        let mut sql = String::from("SELECT id, name, owner_id FROM houses");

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

        let mut sql_query = sqlx::query_as::<_, HouseRow>(&sql);
        for predicate in &query.predicates {
            sql_query = sql_query.bind(&predicate.value);
        }
        sql_query = sql_query.bind(query.limit).bind(query.offset);

        let rows = sql_query
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_house).collect()
    }

    async fn update_one(&self, id: u32, data: House) -> Result<House, String> {
        let row = sqlx::query_as::<_, HouseRow>("UPDATE houses SET name = $1, owner_id = $2 WHERE id = $3 RETURNING id, name, owner_id")
            .bind(data.name())
            .bind(data.owner_id())
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_house(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete(&self, id: u32) -> Result<House, String> {
        let row = sqlx::query_as::<_, HouseRow>("DELETE FROM houses WHERE id = $1 RETURNING id, name, owner_id")
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_house(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<House>, String> {
        let mut deleted = Vec::with_capacity(ids.len());
        for id in ids {
            deleted.push(self.delete(id).await?);
        }
        Ok(deleted)
    }
}
