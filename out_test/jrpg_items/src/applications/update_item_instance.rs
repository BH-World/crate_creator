use crate::domains::{DomainActionPermission, DomainTargetPermission, ItemInstance};
use common::{EntityId, Storage, UseCase};
use user::UserId;
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct UpdateItemInstanceInput {
    pub attack: i64,
    pub defense: i64,
    pub durability: i64,
    pub equipped: bool,
    pub hp: i64,
    pub id: EntityId,
    pub inventory_id: EntityId,
    pub item_id: EntityId,
    pub magic_attack: i64,
    pub owner_id: UserId,
    pub quality: i64,
    pub quantity: i64,
    pub rolled_at: String,
    pub speed: i64,
}

#[derive(serde::Serialize)]
pub struct UpdateItemInstanceOutput {
    pub value: ItemInstance,
}

pub enum UpdateItemInstanceError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait UpdateItemInstanceUseCaseTrait:
    UseCase<UpdateItemInstanceInput, ItemInstance, UpdateItemInstanceError> + Send + Sync
{
}

impl<T> UpdateItemInstanceUseCaseTrait for T where
    T: UseCase<UpdateItemInstanceInput, ItemInstance, UpdateItemInstanceError> + Send + Sync
{
}

pub struct UpdateItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> UpdateItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    pub fn new(storage: S, permission_service: P) -> Self {
        Self {
            storage,
            permission_service,
        }
    }
}

impl<S, P> UseCase<UpdateItemInstanceInput, ItemInstance, UpdateItemInstanceError>
    for UpdateItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: UpdateItemInstanceInput,
    ) -> Result<ItemInstance, UpdateItemInstanceError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::ItemInstances,
                DomainActionPermission::Update,
            )
            .await
            .map_err(UpdateItemInstanceError::Unknown)?;

        if !has_permission {
            return Err(UpdateItemInstanceError::Forbidden);
        }

        self.storage
            .update_one(
                input.id,
                ItemInstance::new(
                    input.owner_id,
                    input.id,
                    input.attack,
                    input.defense,
                    input.durability,
                    input.equipped,
                    input.hp,
                    input.inventory_id,
                    input.item_id,
                    input.magic_attack,
                    input.quality,
                    input.quantity,
                    input.rolled_at,
                    input.speed,
                ),
            )
            .await
            .map_err(UpdateItemInstanceError::Unknown)
    }
}
