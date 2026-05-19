use common::{Entity, EntityId, NamedEntity, EntityName};

use user::UserId;
pub struct House {
    owner_id: UserId,
	id: EntityId,
	name: String,
}

impl House {
    pub fn new(owner_id: UserId, id: EntityId, name: String) -> Self {
        Self {
            owner_id: owner_id,
			id: id,
			name: name
        }
    }

    pub fn owner_id(&self) -> UserId {
        self.owner_id
    }
}

impl Entity for House {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for House {
    fn name(&self) -> &EntityName {
        &self.name
    }
}