use crate::domains::{DomainActionPermission, DomainTargetPermission, House};
use common::{UseCase, Storage, EntityId};
use user_permission::PermissionServiceTrait;

pub struct UpdateHouseInput {
    pub name: Option<String>,
    pub id: EntityId,
}

pub struct UpdateHouseOutput {
    pub value: House,
}

pub enum UpdateHouseError {
    Forbidden,
    Unknown(String),
}

pub trait UpdateHouseUseCaseTrait: UseCase<UpdateHouseInput, House, UpdateHouseError> + Send + Sync {}

impl<T> UpdateHouseUseCaseTrait for T where T: UseCase<UpdateHouseInput, House, UpdateHouseError> + Send + Sync {}

pub struct UpdateHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> UpdateHouseUseCase<S, P>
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

impl<S, P> UseCase<UpdateHouseInput, House, UpdateHouseError> for UpdateHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync
{
    async fn execute(&self, user: i64, input: UpdateHouseInput) -> Result<House, UpdateHouseError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::House,
                DomainActionPermission::Update,
            )
            .await
            .map_err(UpdateHouseError::Unknown)?;

        if !has_permission {
            return Err(UpdateHouseError::Forbidden);
        }

        Err(UpdateHouseError::Unknown("not implemented".to_string()))
    }
}
