use crate::domains::House;
use common::{UseCase, Storage};

pub struct NonExistentUseCaseInput {

}

pub struct NonExistentUseCaseOutput {
    pub houses: Vec<House>,
}

pub enum NonExistentUseCaseError {
    Unknown(String),
}

pub trait NonExistentUseCaseUseCaseTrait: UseCase<NonExistentUseCaseInput, NonExistentUseCaseOutput, NonExistentUseCaseError> + Send + Sync {}

impl<T> NonExistentUseCaseUseCaseTrait for T where T: UseCase<NonExistentUseCaseInput, NonExistentUseCaseOutput, NonExistentUseCaseError> + Send + Sync {}

pub struct NonExistentUseCaseUseCase<S>
where
    S: Storage<House> + Send + Sync,
{
    storage: S,
}

impl<S> NonExistentUseCaseUseCase<S>
where
    S: Storage<House> + Send + Sync
{
    pub fn new(storage: S) -> Self {
        Self { storage }
    }
}

impl<S> UseCase<NonExistentUseCaseInput, NonExistentUseCaseOutput, NonExistentUseCaseError> for NonExistentUseCaseUseCase<S>
where
    S: Storage<House> + Send + Sync
{
    async fn execute(&self, user: i64, input: NonExistentUseCaseInput) -> Result<NonExistentUseCaseOutput, NonExistentUseCaseError> {

        Err(NonExistentUseCaseError::Unknown("not implemented".to_string()))
    }
}
