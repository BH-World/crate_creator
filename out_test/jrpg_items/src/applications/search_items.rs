use crate::domains::{DomainActionPermission, DomainTargetPermission, Item};
use common::{
    EntityId, Storage, StorageListQuery, StoragePredicate, StoragePredicateOperator, UseCase,
};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct SearchItemsInput {
    pub query: String,
}

#[derive(serde::Serialize)]
pub struct SearchItemsOutput {
    pub items: Vec<Item>,
}

pub enum SearchItemsError {
    Forbidden,
    Unknown(String),
}

pub trait SearchItemsUseCaseTrait:
    UseCase<SearchItemsInput, SearchItemsOutput, SearchItemsError> + Send + Sync
{
}

impl<T> SearchItemsUseCaseTrait for T where
    T: UseCase<SearchItemsInput, SearchItemsOutput, SearchItemsError> + Send + Sync
{
}

pub struct SearchItemsUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> SearchItemsUseCase<S, P>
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

impl<S, P> UseCase<SearchItemsInput, SearchItemsOutput, SearchItemsError>
    for SearchItemsUseCase<S, P>
where
    S: Storage<Item> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: SearchItemsInput,
    ) -> Result<SearchItemsOutput, SearchItemsError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Items,
                DomainActionPermission::Read,
            )
            .await
            .map_err(SearchItemsError::Unknown)?;

        if !has_permission {
            return Err(SearchItemsError::Forbidden);
        }

        let res = self
            .storage
            .list(StorageListQuery {
                limit: 100,
                offset: 0,
                predicates: vec![StoragePredicate {
                    field: "name".to_string(),
                    operator: StoragePredicateOperator::Contains,
                    value: input.query.clone(),
                }],
            })
            .await
            .map_err(SearchItemsError::Unknown)?;
        Ok(SearchItemsOutput { items: res })
    }
}
