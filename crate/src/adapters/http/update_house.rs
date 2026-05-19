use common::HttpPresenter;
use std::sync::Arc;
use crate::applications::delete_house;
use crate::applications::list_my_houses;
use crate::applications::get_house;
use crate::applications::update_house;
use crate::applications::create_house;
use axum::{Router, routing::{post, delete, get, patch}};


impl<UpdateHouse, CreateHouse, ListMyHouses, DeleteHouse, GetHouse> HouseHttpPresenter<UpdateHouse, CreateHouse, ListMyHouses, DeleteHouse, GetHouse>
where
    UpdateHouse: UpdateHouseUseCaseTrait + Send + Sync + 'static,
    CreateHouse: CreateHouseUseCaseTrait + Send + Sync + 'static,
    ListMyHouses: ListMyHousesUseCaseTrait + Send + Sync + 'static,
    DeleteHouse: DeleteHouseUseCaseTrait + Send + Sync + 'static,
    GetHouse: GetHouseUseCaseTrait + Send + Sync + 'static
{
    pub(super) async fn update_house(
        State(presenter): State<Arc<Self>>,
        _user_ctx: UserContext,
        Path(id): Path<i32>
    ) -> HttpResult {
        let input = UpdateHouseInput {};
        match presenter.update_house.execute(input).await {
            Ok(output) => Ok(Json(serde_json::json!(output))),
            Err(e) => Err({
                // TODO: Map error to HTTP status
                format!("Use case error: {:?}", e)
            }),
        }
    }
}