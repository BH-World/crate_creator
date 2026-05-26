use crate::domains::{DomainActionPermission, DomainTargetPermission, ItemInstance};
use common::{
    EntityId, Storage, StorageListQuery, StoragePredicate, StoragePredicateOperator, UseCase,
};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct ListItemInstancesInput {
    pub inventory_id: EntityId,
}

#[derive(serde::Serialize)]
pub struct ListItemInstancesOutput {
    pub item_instances: Vec<ItemInstance>,
}

pub enum ListItemInstancesError {
    Forbidden,
    Unknown(String),
}

pub trait ListItemInstancesUseCaseTrait:
    UseCase<ListItemInstancesInput, ListItemInstancesOutput, ListItemInstancesError> + Send + Sync
{
}

impl<T> ListItemInstancesUseCaseTrait for T where
    T: UseCase<ListItemInstancesInput, ListItemInstancesOutput, ListItemInstancesError>
        + Send
        + Sync
{
}

pub struct ListItemInstancesUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> ListItemInstancesUseCase<S, P>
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

impl<S, P> UseCase<ListItemInstancesInput, ListItemInstancesOutput, ListItemInstancesError>
    for ListItemInstancesUseCase<S, P>
where
    S: Storage<ItemInstance> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: ListItemInstancesInput,
    ) -> Result<ListItemInstancesOutput, ListItemInstancesError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::ItemInstances,
                DomainActionPermission::Read,
            )
            .await
            .map_err(ListItemInstancesError::Unknown)?;

        if !has_permission {
            return Err(ListItemInstancesError::Forbidden);
        }

        let res = self
            .storage
            .list(StorageListQuery {
                limit: 100,
                offset: 0,
                predicates: vec![StoragePredicate {
                    field: "inventory_id".to_string(),
                    operator: StoragePredicateOperator::Eq,
                    value: input.inventory_id,
                }],
            })
            .await
            .map_err(ListItemInstancesError::Unknown)?;
        Ok(ListItemInstancesOutput {
            item_instances: res,
        })
    }
}
