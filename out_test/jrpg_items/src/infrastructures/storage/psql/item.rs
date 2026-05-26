#![allow(unused_imports)]
use crate::domains::Item;
use common::EntityId;
use common::{SQLConnector, Storage, StorageListQuery, StoragePredicateOperator};

use common::{Entity, NamedEntity};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
struct ItemRow {
    consumable_effect: String,
    damage_type: String,
    description: String,
    equipment_slot: String,
    id: EntityId,
    item_type: String,
    max_attack: i64,
    max_defense: i64,
    max_hp: i64,
    max_magic_attack: i64,
    max_speed: i64,
    max_stack: i64,
    min_attack: i64,
    min_defense: i64,
    min_hp: i64,
    min_magic_attack: i64,
    min_speed: i64,
    name: String,
    rarity: String,
    sell_price: i64,
    stackable: bool,
}

fn row_to_item(row: ItemRow) -> Result<Item, String> {
    Ok(Item::new(
        row.id,
        row.name,
        row.consumable_effect,
        row.damage_type,
        row.description,
        row.equipment_slot,
        row.item_type,
        row.max_attack,
        row.max_defense,
        row.max_hp,
        row.max_magic_attack,
        row.max_speed,
        row.max_stack,
        row.min_attack,
        row.min_defense,
        row.min_hp,
        row.min_magic_attack,
        row.min_speed,
        row.rarity,
        row.sell_price,
        row.stackable,
    ))
}

#[derive(Clone)]
pub struct PostgresItemStorage {
    db: SQLConnector,
}

impl PostgresItemStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }
}

impl Storage<Item> for PostgresItemStorage {
    async fn save_one(&self, data: Item) -> Result<Item, String> {
        eprintln!("[storage::PostgresItemStorage] save_one called");
        let row = sqlx::query_as::<_, ItemRow>("INSERT INTO items (consumable_effect, damage_type, description, equipment_slot, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20) RETURNING consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable")
            .bind(data.consumable_effect())
            .bind(data.damage_type())
            .bind(data.description())
            .bind(data.equipment_slot())
            .bind(data.item_type())
            .bind(data.max_attack())
            .bind(data.max_defense())
            .bind(data.max_hp())
            .bind(data.max_magic_attack())
            .bind(data.max_speed())
            .bind(data.max_stack())
            .bind(data.min_attack())
            .bind(data.min_defense())
            .bind(data.min_hp())
            .bind(data.min_magic_attack())
            .bind(data.min_speed())
            .bind(data.name())
            .bind(data.rarity())
            .bind(data.sell_price())
            .bind(data.stackable())
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row_to_item(row)
    }

    async fn save_many(&self, data: Vec<Item>) -> Result<Vec<Item>, String> {
        let mut saved = Vec::with_capacity(data.len());
        for item in data {
            saved.push(self.save_one(item).await?);
        }
        Ok(saved)
    }

    async fn find_one(&self, id: EntityId) -> Result<Option<Item>, String> {
        eprintln!("[storage::PostgresItemStorage] find_one id={}", id);
        let row = sqlx::query_as::<_, ItemRow>("SELECT consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable FROM items WHERE id = $1")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        row.map(row_to_item).transpose()
    }

    async fn find_many(&self, ids: Vec<EntityId>) -> Result<Vec<Item>, String> {
        eprintln!(
            "[storage::PostgresItemStorage] find_many ids_count={}",
            ids.len()
        );
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let rows = sqlx::query_as::<_, ItemRow>("SELECT consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable FROM items WHERE id = ANY($1) ORDER BY id")
            .bind(&ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_item).collect()
    }

    async fn list(&self, query: StorageListQuery) -> Result<Vec<Item>, String> {
        eprintln!(
            "[storage::PostgresItemStorage] list limit={} offset={} predicates={}",
            query.limit,
            query.offset,
            query.predicates.len()
        );
        let mut sql = String::from(
            "SELECT consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable FROM items",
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

        let mut sql_query = sqlx::query_as::<_, ItemRow>(&sql);
        for predicate in &query.predicates {
            sql_query = sql_query.bind(&predicate.value);
        }
        sql_query = sql_query.bind(query.limit).bind(query.offset);

        let rows = sql_query
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        rows.into_iter().map(row_to_item).collect()
    }

    async fn update_one(&self, id: EntityId, data: Item) -> Result<Item, String> {
        eprintln!("[storage::PostgresItemStorage] update_one id={}", id);
        let row = sqlx::query_as::<_, ItemRow>("UPDATE items SET consumable_effect = $1, damage_type = $2, description = $3, equipment_slot = $4, item_type = $5, max_attack = $6, max_defense = $7, max_hp = $8, max_magic_attack = $9, max_speed = $10, max_stack = $11, min_attack = $12, min_defense = $13, min_hp = $14, min_magic_attack = $15, min_speed = $16, name = $17, rarity = $18, sell_price = $19, stackable = $20 WHERE id = $21 RETURNING consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable")
            .bind(data.consumable_effect())
            .bind(data.damage_type())
            .bind(data.description())
            .bind(data.equipment_slot())
            .bind(data.item_type())
            .bind(data.max_attack())
            .bind(data.max_defense())
            .bind(data.max_hp())
            .bind(data.max_magic_attack())
            .bind(data.max_speed())
            .bind(data.max_stack())
            .bind(data.min_attack())
            .bind(data.min_defense())
            .bind(data.min_hp())
            .bind(data.min_magic_attack())
            .bind(data.min_speed())
            .bind(data.name())
            .bind(data.rarity())
            .bind(data.sell_price())
            .bind(data.stackable())
            .bind(i64::from(id))
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_item(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete(&self, id: EntityId) -> Result<Item, String> {
        eprintln!("[storage::PostgresItemStorage] delete id={}", id);
        let row = sqlx::query_as::<_, ItemRow>("DELETE FROM items WHERE id = $1 RETURNING consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

        match row {
            Some(row) => row_to_item(row),
            None => Err("record not found".to_string()),
        }
    }

    async fn delete_many(&self, ids: Vec<EntityId>) -> Result<Vec<Item>, String> {
        let rows = sqlx::query_as::<_, ItemRow>("DELETE FROM items WHERE id = $1 RETURNING consumable_effect, damage_type, description, equipment_slot, id, item_type, max_attack, max_defense, max_hp, max_magic_attack, max_speed, max_stack, min_attack, min_defense, min_hp, min_magic_attack, min_speed, name, rarity, sell_price, stackable")
            .bind(ids)
            .fetch_all(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;
        rows.into_iter().map(row_to_item).collect()
    }
}
