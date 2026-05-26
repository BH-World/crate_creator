use common::{Entity, EntityId, EntityName, NamedEntity};

#[derive(Debug, Clone, serde::Serialize)]
pub struct Recipe {
    id: EntityId,
    name: String,
    output_item_id: EntityId,
    output_quantity: i64,
    station: String,
}

impl Recipe {
    pub fn new(
        id: EntityId,
        name: String,
        output_item_id: EntityId,
        output_quantity: i64,
        station: String,
    ) -> Self {
        Self {
            id: id,
            name: name,
            output_item_id: output_item_id,
            output_quantity: output_quantity,
            station: station,
        }
    }

    pub fn output_item_id(&self) -> EntityId {
        self.output_item_id
    }
    pub fn output_quantity(&self) -> i64 {
        self.output_quantity
    }
    pub fn station(&self) -> &str {
        &self.station
    }
}

impl Entity for Recipe {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for Recipe {
    fn name(&self) -> &EntityName {
        &self.name
    }
}
