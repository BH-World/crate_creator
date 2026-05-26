use crate::domains::{DomainActionPermission, DomainTargetPermission, Item};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct UpdateItemInput {
    pub consumable_effect: String,
    pub damage_type: String,
    pub description: String,
    pub equipment_slot: String,
    pub id: EntityId,
    pub item_type: String,
    pub max_attack: i64,
    pub max_defense: i64,
    pub max_hp: i64,
    pub max_magic_attack: i64,
    pub max_speed: i64,
    pub max_stack: i64,
    pub min_attack: i64,
    pub min_defense: i64,
    pub min_hp: i64,
    pub min_magic_attack: i64,
    pub min_speed: i64,
    pub name: String,
    pub rarity: String,
    pub sell_price: i64,
    pub stackable: bool,
}

#[derive(serde::Serialize)]
pub struct UpdateItemOutput {
    pub value: Item,
}

pub enum UpdateItemError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait UpdateItemUseCaseTrait:
    UseCase<UpdateItemInput, Item, UpdateItemError> + Send + Sync
{
}

impl<T> UpdateItemUseCaseTrait for T where
    T: UseCase<UpdateItemInput, Item, UpdateItemError> + Send + Sync
{
}

pub struct UpdateItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> UpdateItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    pub fn new(storage: S, permission_service: P) -> Self {
        Self {
            storage,
            permission_service,
        }
    }
}

impl<S, P> UseCase<UpdateItemInput, Item, UpdateItemError> for UpdateItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: UpdateItemInput,
    ) -> Result<Item, UpdateItemError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Items,
                DomainActionPermission::Update,
            )
            .await
            .map_err(UpdateItemError::Unknown)?;

        if !has_permission {
            return Err(UpdateItemError::Forbidden);
        }

        self.storage
            .update_one(
                input.id,
                Item::new(
                    input.id,
                    input.name,
                    input.consumable_effect,
                    input.damage_type,
                    input.description,
                    input.equipment_slot,
                    input.item_type,
                    input.max_attack,
                    input.max_defense,
                    input.max_hp,
                    input.max_magic_attack,
                    input.max_speed,
                    input.max_stack,
                    input.min_attack,
                    input.min_defense,
                    input.min_hp,
                    input.min_magic_attack,
                    input.min_speed,
                    input.rarity,
                    input.sell_price,
                    input.stackable,
                ),
            )
            .await
            .map_err(UpdateItemError::Unknown)
    }
}
