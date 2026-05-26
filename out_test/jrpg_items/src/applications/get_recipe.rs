use crate::domains::{DomainActionPermission, DomainTargetPermission, Recipe};
use common::{EntityId, Storage, UseCase};
use user_permission::PermissionServiceTrait;

#[allow(unused_variables)]

pub struct GetRecipeInput {
    pub id: EntityId,
}

#[derive(serde::Serialize)]
pub struct GetRecipeOutput {
    pub value: Recipe,
}

pub enum GetRecipeError {
    NotFound,
    Forbidden,
    Unknown(String),
}

pub trait GetRecipeUseCaseTrait:
    UseCase<GetRecipeInput, Recipe, GetRecipeError> + Send + Sync
{
}

impl<T> GetRecipeUseCaseTrait for T where
    T: UseCase<GetRecipeInput, Recipe, GetRecipeError> + Send + Sync
{
}

pub struct GetRecipeUseCase<S, P>
where
    S: Storage<Recipe> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    storage: S,
    permission_service: P,
}

impl<S, P> GetRecipeUseCase<S, P>
where
    S: Storage<Recipe> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    pub fn new(storage: S, permission_service: P) -> Self {
        Self {
            storage,
            permission_service,
        }
    }
}

impl<S, P> UseCase<GetRecipeInput, Recipe, GetRecipeError> for GetRecipeUseCase<S, P>
where
    S: Storage<Recipe> + Send + Sync,
    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,
{
    async fn execute(
        &self,
        user: EntityId,
        input: GetRecipeInput,
    ) -> Result<Recipe, GetRecipeError> {
        let has_permission = self
            .permission_service
            .check_permission(
                user,
                DomainTargetPermission::Recipes,
                DomainActionPermission::Read,
            )
            .await
            .map_err(GetRecipeError::Unknown)?;

        if !has_permission {
            return Err(GetRecipeError::Forbidden);
        }

        self.storage
            .find_one(input.id)
            .await
            .map_err(GetRecipeError::Unknown)?
            .ok_or(GetRecipeError::NotFound)
    }
}
