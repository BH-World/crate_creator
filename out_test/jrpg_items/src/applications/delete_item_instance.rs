use crate::domains::{DomainActionPermission, DomainTargetPermission, ItemInstance};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct DeleteItemInstanceInput {
    pub id: EntityId,
}

#[derive(serde::Serialize)]
pub struct DeleteItemInstanceOutput {
    pub value: ItemInstance,
}

pub enum DeleteItemInstanceError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait DeleteItemInstanceUseCaseTrait:
    UseCase<DeleteItemInstanceInput, ItemInstance, DeleteItemInstanceError> + Send + Sync
{
}

impl<T> DeleteItemInstanceUseCaseTrait for T where
    T: UseCase<DeleteItemInstanceInput, ItemInstance, DeleteItemInstanceError> + Send + Sync
{
}

pub struct DeleteItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> DeleteItemInstanceUseCase<S, P>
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

impl<S, P> UseCase<DeleteItemInstanceInput, ItemInstance, DeleteItemInstanceError>
    for DeleteItemInstanceUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: DeleteItemInstanceInput,
    ) -> Result<ItemInstance, DeleteItemInstanceError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::ItemInstances,
                DomainActionPermission::Delete,
            )
            .await
            .map_err(DeleteItemInstanceError::Unknown)?;

        if !has_permission {
            return Err(DeleteItemInstanceError::Forbidden);
        }

        self.storage
            .delete(input.id)
            .await
            .map_err(DeleteItemInstanceError::Unknown)
    }
}
