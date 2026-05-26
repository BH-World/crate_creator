use common::{Entity, EntityId};

use user::UserId;
#[derive(Debug, Clone, serde::Serialize)]
pub struct ItemInstance {
    owner_id: UserId,
    id: EntityId,
    attack: i64,
    defense: i64,
    durability: i64,
    equipped: bool,
    hp: i64,
    inventory_id: EntityId,
    item_id: EntityId,
    magic_attack: i64,
    quality: i64,
    quantity: i64,
    rolled_at: String,
    speed: i64,
}

impl ItemInstance {
    pub fn new(
        owner_id: UserId,
        id: EntityId,
        attack: i64,
        defense: i64,
        durability: i64,
        equipped: bool,
        hp: i64,
        inventory_id: EntityId,
        item_id: EntityId,
        magic_attack: i64,
        quality: i64,
        quantity: i64,
        rolled_at: String,
        speed: i64,
    ) -> Self {
        Self {
            owner_id: owner_id,
            id: id,
            attack: attack,
            defense: defense,
            durability: durability,
            equipped: equipped,
            hp: hp,
            inventory_id: inventory_id,
            item_id: item_id,
            magic_attack: magic_attack,
            quality: quality,
            quantity: quantity,
            rolled_at: rolled_at,
            speed: speed,
        }
    }

    pub fn owner_id(&self) -> UserId {
        self.owner_id
    }
    pub fn attack(&self) -> i64 {
        self.attack
    }
    pub fn defense(&self) -> i64 {
        self.defense
    }
    pub fn durability(&self) -> i64 {
        self.durability
    }
    pub fn equipped(&self) -> bool {
        self.equipped
    }
    pub fn hp(&self) -> i64 {
        self.hp
    }
    pub fn inventory_id(&self) -> EntityId {
        self.inventory_id
    }
    pub fn item_id(&self) -> EntityId {
        self.item_id
    }
    pub fn magic_attack(&self) -> i64 {
        self.magic_attack
    }
    pub fn quality(&self) -> i64 {
        self.quality
    }
    pub fn quantity(&self) -> i64 {
        self.quantity
    }
    pub fn rolled_at(&self) -> &str {
        &self.rolled_at
    }
    pub fn speed(&self) -> i64 {
        self.speed
    }
}

impl Entity for ItemInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
