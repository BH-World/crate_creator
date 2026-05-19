use crate::domains::{DomainActionPermission, DomainTargetPermission, House};
use common::{UseCase, EntityId};
use user_permission::PermissionServiceTrait;

pub struct DeleteHouseInput {
    pub id: EntityId,
}

pub struct DeleteHouseOutput {
    pub value: House,
}

pub enum DeleteHouseError {
    Forbidden,
    Unknown(String),
}

pub trait DeleteHouseUseCaseTrait: UseCase<DeleteHouseInput, House, DeleteHouseError> + Send + Sync {}

impl<T> DeleteHouseUseCaseTrait for T where T: UseCase<DeleteHouseInput, House, DeleteHouseError> + Send + Sync {}

pub struct DeleteHouseUseCase;

impl DeleteHouseUseCase {
    pub fn new() -> Self {
        Self
    }
}

impl UseCase<DeleteHouseInput, House, DeleteHouseError> for DeleteHouseUseCase {
    async fn execute(&self, user: i64, input: DeleteHouseInput) -> Result<House, DeleteHouseError> {

        Err(DeleteHouseError::Unknown("not implemented".to_string()))
    }
}
