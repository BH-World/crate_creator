use crate::domains::{DomainActionPermission, DomainTargetPermission, House};
use common::{UseCase, Storage, EntityId};
use user_permission::PermissionServiceTrait;

pub struct GetHouseInput {
    pub id: EntityId,
}

pub struct GetHouseOutput {
    pub value: House,
}

pub enum GetHouseError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait GetHouseUseCaseTrait: UseCase<GetHouseInput, House, GetHouseError> + Send + Sync {}

impl<T> GetHouseUseCaseTrait for T where T: UseCase<GetHouseInput, House, GetHouseError> + Send + Sync {}

pub struct GetHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> GetHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync
{
    pub fn new(storage: S, permission_service: P) -> Self {
        Self {
            storage,
            permission_service,
        }
    }
}

impl<S, P> UseCase<GetHouseInput, House, GetHouseError> for GetHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync
{
    async fn execute(&self, user: i64, input: GetHouseInput) -> Result<House, GetHouseError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::House,
                DomainActionPermission::Read,
            )
            .await
            .map_err(GetHouseError::Unknown)?;

        if !has_permission {
            return Err(GetHouseError::Forbidden);
        }

        self.storage
            .find_one(input.id)
            .await
            .map_err(GetHouseError::Unknown)?
            .ok_or(GetHouseError::NotFound)
    }
}
