use crate::domains::House;
use common::{UseCase, Storage, StorageListQuery, StoragePredicate, StoragePredicateOperator};

pub struct ListMyHousesInput {

}

pub struct ListMyHousesOutput {
    pub houses: Vec<House>,
}

pub enum ListMyHousesError {
    Forbidden,
    Unknown(String),
}

pub trait ListMyHousesUseCaseTrait: UseCase<ListMyHousesInput, ListMyHousesOutput, ListMyHousesError> + Send + Sync {}

impl<T> ListMyHousesUseCaseTrait for T where T: UseCase<ListMyHousesInput, ListMyHousesOutput, ListMyHousesError> + Send + Sync {}

pub struct ListMyHousesUseCase<S>
where
    S: Storage<House> + Send + Sync,
{
    storage: S,
}

impl<S> ListMyHousesUseCase<S>
where
    S: Storage<House> + Send + Sync
{
    pub fn new(storage: S) -> Self {
        Self { storage }
    }
}

impl<S> UseCase<ListMyHousesInput, ListMyHousesOutput, ListMyHousesError> for ListMyHousesUseCase<S>
where
    S: Storage<House> + Send + Sync
{
    async fn execute(&self, user: i64, input: ListMyHousesInput) -> Result<ListMyHousesOutput, ListMyHousesError> {

        let query = StorageListQuery {
            limit: 100,
            offset: 0,
            predicates: vec![StoragePredicate {
                field: "owner_id".to_string(),
                operator: StoragePredicateOperator::Eq,
                value: user.to_string(),
            }],
        };

        let houses = self
            .storage
            .list(query)
            .await
            .map_err(ListMyHousesError::Unknown)?;

        Ok(ListMyHousesOutput { houses })
    }
}
