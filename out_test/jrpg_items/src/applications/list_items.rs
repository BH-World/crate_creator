use crate::domains::{DomainActionPermission, DomainTargetPermission, Item};
use common::{
    EntityId, Storage, StorageListQuery, StoragePredicate, StoragePredicateOperator, UseCase,
};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct ListItemsInput {}

#[derive(serde::Serialize)]
pub struct ListItemsOutput {
    pub items: Vec<Item>,
}

pub enum ListItemsError {
    Unknown(String),
    Forbidden,
}

pub trait ListItemsUseCaseTrait:
    UseCase<ListItemsInput, ListItemsOutput, ListItemsError> + Send + Sync
{
}

impl<T> ListItemsUseCaseTrait for T where
    T: UseCase<ListItemsInput, ListItemsOutput, ListItemsError> + Send + Sync
{
}

pub struct ListItemsUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> ListItemsUseCase<S, P>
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

impl<S, P> UseCase<ListItemsInput, ListItemsOutput, ListItemsError> for ListItemsUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: ListItemsInput,
    ) -> Result<ListItemsOutput, ListItemsError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Items,
                DomainActionPermission::Read,
            )
            .await
            .map_err(ListItemsError::Unknown)?;

        if !has_permission {
            return Err(ListItemsError::Forbidden);
        }

        let res = self
            .storage
            .list(StorageListQuery {
                limit: 100,
                offset: 0,
                predicates: vec![],
            })
            .await
            .map_err(ListItemsError::Unknown)?;
        Ok(ListItemsOutput { items: res })
    }
}
