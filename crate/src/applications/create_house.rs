use crate::domains::{DomainActionPermission, DomainTargetPermission, House};
use common::{UseCase, Storage, EntityId};
use user_permission::PermissionServiceTrait;
use user::UserId;

pub struct CreateHouseInput {
    pub owner_id: UserId,
    pub name: String,
}

pub struct CreateHouseOutput {
    pub value: House,
}

pub enum CreateHouseError {
    Forbidden,
    Validation,
    Unknown(String),
}

pub trait CreateHouseUseCaseTrait: UseCase<CreateHouseInput, House, CreateHouseError> + Send + Sync {}

impl<T> CreateHouseUseCaseTrait for T where T: UseCase<CreateHouseInput, House, CreateHouseError> + Send + Sync {}

pub struct CreateHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> CreateHouseUseCase<S, P>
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

impl<S, P> UseCase<CreateHouseInput, House, CreateHouseError> for CreateHouseUseCase<S, P>
where
    S: Storage<House> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync
{
    async fn execute(&self, user: i64, input: CreateHouseInput) -> Result<House, CreateHouseError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::House,
                DomainActionPermission::Create,
            )
            .await
            .map_err(CreateHouseError::Unknown)?;

        if !has_permission {
            return Err(CreateHouseError::Forbidden);
        }

        let data = House::new(input.owner_id, EntityId::default(), input.name);
        self.storage
            .save_one(data)
            .await
            .map_err(CreateHouseError::Unknown)
    }
}
