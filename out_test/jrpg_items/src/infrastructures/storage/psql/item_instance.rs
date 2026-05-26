#![allow(unused_imports)]
use crate::domains::ItemInstance;
use common::EntityId;
use common::{SQLConnector, Storage, StorageListQuery, StoragePredicateOperator};
use user::UserId;

use common::Entity;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
struct ItemInstanceRow {
    attack: i64,
    defense: i64,
    durability: i64,
    equipped: bool,
    hp: i64,
    id: EntityId,
    inventory_id: EntityId,
    item_id: EntityId,
    magic_attack: i64,
    owner_id: UserId,
    quality: i64,
    quantity: i64,
    rolled_at: String,
    speed: i64,
}

fn row_to_item_instance(row: ItemInstanceRow) -> Result<ItemInstance, String> {
    Ok(ItemInstance::new(
        row.owner_id,
        row.id,
        row.attack,
        row.defense,
        row.durability,
        row.equipped,
        row.hp,
        row.inventory_id,
        row.item_id,
        row.magic_attack,
        row.quality,
        row.quantity,
        row.rolled_at,
        row.speed,
    ))
}

#[derive(Clone)]
pub struct PostgresItemInstanceStorage {
    db: SQLConnector,
}

impl PostgresItemInstanceStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<ItemInstance> for PostgresItemInstanceStorage {
    async fn save_one(&self, data: ItemInstance) -> Result<ItemInstance, String> {
        eprintln!("[storage::PostgresItemInstanceStorage] save_one called");
        let row = sqlx::query_as::<_, ItemInstanceRow>("INSERT INTO item_instances (attack, defense, durability, equipped, hp, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) RETURNING attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed")
            .bind(data.attack())
            .bind(data.defense())
            .bind(data.durability())
            .bind(data.equipped())
            .bind(data.hp())
            .bind(data.inventory_id())
            .bind(data.item_id())
            .bind(data.magic_attack())
            .bind(data.owner_id())
            .bind(data.quality())
            .bind(data.quantity())
            .bind(data.rolled_at())
            .bind(data.speed())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row_to_item_instance(row)
    }

    async fn save_many(&self, data: Vec<ItemInstance>) -> Result<Vec<ItemInstance>, String> {
        let mut saved = Vec::with_capacity(data.len());
        for item in data {
            saved.push(self.save_one(item).await?);
        }
        Ok(saved)
    }

    async fn find_one(&self, id: EntityId) -> Result<Option<ItemInstance>, String> {
        eprintln!("[storage::PostgresItemInstanceStorage] find_one id={}", id);
        let row = sqlx::query_as::<_, ItemInstanceRow>("SELECT attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed FROM item_instances WHERE id = $1")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(row_to_item_instance).transpose()
    }

    async fn find_many(&self, ids: Vec<EntityId>) -> Result<Vec<ItemInstance>, String> {
        eprintln!(
            "[storage::PostgresItemInstanceStorage] find_many ids_count={}",
            ids.len()
        );
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let rows = sqlx::query_as::<_, ItemInstanceRow>("SELECT attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed FROM item_instances WHERE id = ANY($1) ORDER BY id")
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_item_instance).collect()
    }

    async fn list(&self, query: StorageListQuery) -> Result<Vec<ItemInstance>, String> {
        eprintln!(
            "[storage::PostgresItemInstanceStorage] list limit={} offset={} predicates={}",
            query.limit,
            query.offset,
            query.predicates.len()
        );
        let mut sql = String::from(
            "SELECT attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed FROM item_instances",
        );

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

        let mut sql_query = sqlx::query_as::<_, ItemInstanceRow>(&sql);
        for predicate in &query.predicates {
            sql_query = sql_query.bind(&predicate.value);
        }
        sql_query = sql_query.bind(query.limit).bind(query.offset);

        let rows = sql_query
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_item_instance).collect()
    }

    async fn update_one(&self, id: EntityId, data: ItemInstance) -> Result<ItemInstance, String> {
        eprintln!(
            "[storage::PostgresItemInstanceStorage] update_one id={}",
            id
        );
        let row = sqlx::query_as::<_, ItemInstanceRow>("UPDATE item_instances SET attack = $1, defense = $2, durability = $3, equipped = $4, hp = $5, inventory_id = $6, item_id = $7, magic_attack = $8, owner_id = $9, quality = $10, quantity = $11, rolled_at = $12, speed = $13 WHERE id = $14 RETURNING attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed")
            .bind(data.attack())
            .bind(data.defense())
            .bind(data.durability())
            .bind(data.equipped())
            .bind(data.hp())
            .bind(data.inventory_id())
            .bind(data.item_id())
            .bind(data.magic_attack())
            .bind(data.owner_id())
            .bind(data.quality())
            .bind(data.quantity())
            .bind(data.rolled_at())
            .bind(data.speed())
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_item_instance(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete(&self, id: EntityId) -> Result<ItemInstance, String> {
        eprintln!("[storage::PostgresItemInstanceStorage] delete id={}", id);
        let row = sqlx::query_as::<_, ItemInstanceRow>("DELETE FROM item_instances WHERE id = $1 RETURNING attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_item_instance(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete_many(&self, ids: Vec<EntityId>) -> Result<Vec<ItemInstance>, String> {
        let rows = sqlx::query_as::<_, ItemInstanceRow>("DELETE FROM item_instances WHERE id = $1 RETURNING attack, defense, durability, equipped, hp, id, inventory_id, item_id, magic_attack, owner_id, quality, quantity, rolled_at, speed")
            .bind(ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;
        rows.into_iter().map(row_to_item_instance).collect()
    }
}
