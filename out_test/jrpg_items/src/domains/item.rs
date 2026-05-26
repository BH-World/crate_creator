use common::{Entity, EntityId, EntityName, NamedEntity};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Item {
    id: EntityId,
    name: String,
    consumable_effect: String,
    damage_type: String,
    description: String,
    equipment_slot: String,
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
    rarity: String,
    sell_price: i64,
    stackable: bool,
}

impl Item {
    pub fn new(
        id: EntityId,
        name: String,
        consumable_effect: String,
        damage_type: String,
        description: String,
        equipment_slot: String,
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
        rarity: String,
        sell_price: i64,
        stackable: bool,
    ) -> Self {
        Self {
            id: id,
            name: name,
            consumable_effect: consumable_effect,
            damage_type: damage_type,
            description: description,
            equipment_slot: equipment_slot,
            item_type: item_type,
            max_attack: max_attack,
            max_defense: max_defense,
            max_hp: max_hp,
            max_magic_attack: max_magic_attack,
            max_speed: max_speed,
            max_stack: max_stack,
            min_attack: min_attack,
            min_defense: min_defense,
            min_hp: min_hp,
            min_magic_attack: min_magic_attack,
            min_speed: min_speed,
            rarity: rarity,
            sell_price: sell_price,
            stackable: stackable,
        }
    }

    pub fn consumable_effect(&self) -> &str {
        &self.consumable_effect
    }
    pub fn damage_type(&self) -> &str {
        &self.damage_type
    }
    pub fn description(&self) -> &str {
        &self.description
    }
    pub fn equipment_slot(&self) -> &str {
        &self.equipment_slot
    }
    pub fn item_type(&self) -> &str {
        &self.item_type
    }
    pub fn max_attack(&self) -> i64 {
        self.max_attack
    }
    pub fn max_defense(&self) -> i64 {
        self.max_defense
    }
    pub fn max_hp(&self) -> i64 {
        self.max_hp
    }
    pub fn max_magic_attack(&self) -> i64 {
        self.max_magic_attack
    }
    pub fn max_speed(&self) -> i64 {
        self.max_speed
    }
    pub fn max_stack(&self) -> i64 {
        self.max_stack
    }
    pub fn min_attack(&self) -> i64 {
        self.min_attack
    }
    pub fn min_defense(&self) -> i64 {
        self.min_defense
    }
    pub fn min_hp(&self) -> i64 {
        self.min_hp
    }
    pub fn min_magic_attack(&self) -> i64 {
        self.min_magic_attack
    }
    pub fn min_speed(&self) -> i64 {
        self.min_speed
    }
    pub fn rarity(&self) -> &str {
        &self.rarity
    }
    pub fn sell_price(&self) -> i64 {
        self.sell_price
    }
    pub fn stackable(&self) -> bool {
        self.stackable
    }
}

impl Entity for Item {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for Item {
    fn name(&self) -> &EntityName {
        &self.name
    }
}
