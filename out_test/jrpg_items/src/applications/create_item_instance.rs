use crate::domains::{DomainActionPermission, DomainTargetPermission, ItemInstance};
use common::{EntityId, Storage, UseCase};
use user::UserId;
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct CreateItemInstanceInput {
    pub consumable_effect: String,
    pub damage_type: String,
    pub equipment_slot: String,
    pub inventory_id: EntityId,
    pub item_id: EntityId,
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
    pub owner_id: UserId,
    pub quantity: i64,
    pub rarity: String,
    pub sell_price: i64,
    pub stackable: bool,
}

#[derive(serde::Serialize)]
pub struct CreateItemInstanceOutput {
    pub value: ItemInstance,
}

pub enum CreateItemInstanceError {
    Forbidden,
    Unknown(String),
}

pub trait CreateItemInstanceUseCaseTrait:
    UseCase<CreateItemInstanceInput, ItemInstance, CreateItemInstanceError> + Send + Sync
{
}

impl<T> CreateItemInstanceUseCaseTrait for T where
    T: UseCase<CreateItemInstanceInput, ItemInstance, CreateItemInstanceError> + Send + Sync
{
}

pub struct CreateItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> CreateItemInstanceUseCase<S, P>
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

impl<S, P> UseCase<CreateItemInstanceInput, ItemInstance, CreateItemInstanceError>
    for CreateItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: CreateItemInstanceInput,
    ) -> Result<ItemInstance, CreateItemInstanceError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::ItemInstances,
                DomainActionPermission::Create,
            )
            .await
            .map_err(CreateItemInstanceError::Unknown)?;

        if !has_permission {
            return Err(CreateItemInstanceError::Forbidden);
        }

        self.storage
            .save_one(ItemInstance::new(
                input.owner_id,
                EntityId::default(),
                attack,
                defense,
                100,
                false,
                hp,
                input.inventory_id,
                input.item_id,
                magic_attack,
                0,
                quantity,
                rolled_at,
                speed,
            ))
            .await
            .map_err(CreateItemInstanceError::Unknown)
    }
}
