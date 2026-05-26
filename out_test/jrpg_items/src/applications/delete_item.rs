use crate::domains::{DomainActionPermission, DomainTargetPermission, Item};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct DeleteItemInput {
    pub id: EntityId,
}

#[derive(serde::Serialize)]
pub struct DeleteItemOutput {
    pub value: Item,
}

pub enum DeleteItemError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait DeleteItemUseCaseTrait:
    UseCase<DeleteItemInput, Item, DeleteItemError> + Send + Sync
{
}

impl<T> DeleteItemUseCaseTrait for T where
    T: UseCase<DeleteItemInput, Item, DeleteItemError> + Send + Sync
{
}

pub struct DeleteItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> DeleteItemUseCase<S, P>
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

impl<S, P> UseCase<DeleteItemInput, Item, DeleteItemError> for DeleteItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: DeleteItemInput,
    ) -> Result<Item, DeleteItemError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Items,
                DomainActionPermission::Delete,
            )
            .await
            .map_err(DeleteItemError::Unknown)?;

        if !has_permission {
            return Err(DeleteItemError::Forbidden);
        }

        self.storage
            .delete(input.id)
            .await
            .map_err(DeleteItemError::Unknown)
    }
}
