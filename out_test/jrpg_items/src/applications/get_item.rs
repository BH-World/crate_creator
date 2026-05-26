use crate::domains::{DomainActionPermission, DomainTargetPermission, Item};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct GetItemInput {
    pub id: EntityId,
}

#[derive(serde::Serialize)]
pub struct GetItemOutput {
    pub value: Item,
}

pub enum GetItemError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait GetItemUseCaseTrait: UseCase<GetItemInput, Item, GetItemError> + Send + Sync {}

impl<T> GetItemUseCaseTrait for T where T: UseCase<GetItemInput, Item, GetItemError> + Send + Sync {}

pub struct GetItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> GetItemUseCase<S, P>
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

impl<S, P> UseCase<GetItemInput, Item, GetItemError> for GetItemUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(&self, user: EntityId, input: GetItemInput) -> Result<Item, GetItemError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Items,
                DomainActionPermission::Read,
            )
            .await
            .map_err(GetItemError::Unknown)?;

        if !has_permission {
            return Err(GetItemError::Forbidden);
        }

        self.storage
            .find_one(input.id)
            .await
            .map_err(GetItemError::Unknown)?
            .ok_or(GetItemError::NotFound)
    }
}
