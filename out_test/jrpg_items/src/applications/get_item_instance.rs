use crate::domains::{DomainActionPermission, DomainTargetPermission, ItemInstance};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct GetItemInstanceInput {
    pub id: EntityId,
}

#[derive(serde::Serialize)]
pub struct GetItemInstanceOutput {
    pub value: ItemInstance,
}

pub enum GetItemInstanceError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait GetItemInstanceUseCaseTrait:
    UseCase<GetItemInstanceInput, ItemInstance, GetItemInstanceError> + Send + Sync
{
}

impl<T> GetItemInstanceUseCaseTrait for T where
    T: UseCase<GetItemInstanceInput, ItemInstance, GetItemInstanceError> + Send + Sync
{
}

pub struct GetItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> GetItemInstanceUseCase<S, P>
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

impl<S, P> UseCase<GetItemInstanceInput, ItemInstance, GetItemInstanceError>
    for GetItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: GetItemInstanceInput,
    ) -> Result<ItemInstance, GetItemInstanceError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::ItemInstances,
                DomainActionPermission::Read,
            )
            .await
            .map_err(GetItemInstanceError::Unknown)?;

        if !has_permission {
            return Err(GetItemInstanceError::Forbidden);
        }

        self.storage
            .find_one(input.id)
            .await
            .map_err(GetItemInstanceError::Unknown)?
            .ok_or(GetItemInstanceError::NotFound)
    }
}
