#![allow(unused_imports, unreachable_patterns, unused_variables)]
use crate::adapters::http::presenter::JrpgItemsHttpPresenter;
use crate::applications::create_item::*;
use crate::applications::create_item_instance::*;
use crate::applications::delete_item::*;
use crate::applications::delete_item_instance::*;
use crate::applications::get_item::*;
use crate::applications::get_item_instance::*;
use crate::applications::get_recipe::*;
use crate::applications::list_item_instances::*;
use crate::applications::list_items::*;
use crate::applications::search_items::*;
use crate::applications::update_item::*;
use crate::applications::update_item_instance::*;
use auth::UserContext;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::{Json, extract::State};
use common::EntityId;
use common::HttpError;
use common::HttpResult;
use std::sync::Arc;

impl<
    CreateItem,
    CreateItemInstance,
    DeleteItem,
    DeleteItemInstance,
    GetItem,
    GetItemInstance,
    GetRecipe,
    ListItemInstances,
    ListItems,
    SearchItems,
    UpdateItem,
    UpdateItemInstance,
>
    JrpgItemsHttpPresenter<
        CreateItem,
        CreateItemInstance,
        DeleteItem,
        DeleteItemInstance,
        GetItem,
        GetItemInstance,
        GetRecipe,
        ListItemInstances,
        ListItems,
        SearchItems,
        UpdateItem,
        UpdateItemInstance,
    >
where
    CreateItem: CreateItemUseCaseTrait + Send + Sync + 'static,
    CreateItemInstance: CreateItemInstanceUseCaseTrait + Send + Sync + 'static,
    DeleteItem: DeleteItemUseCaseTrait + Send + Sync + 'static,
    DeleteItemInstance: DeleteItemInstanceUseCaseTrait + Send + Sync + 'static,
    GetItem: GetItemUseCaseTrait + Send + Sync + 'static,
    GetItemInstance: GetItemInstanceUseCaseTrait + Send + Sync + 'static,
    GetRecipe: GetRecipeUseCaseTrait + Send + Sync + 'static,
    ListItemInstances: ListItemInstancesUseCaseTrait + Send + Sync + 'static,
    ListItems: ListItemsUseCaseTrait + Send + Sync + 'static,
    SearchItems: SearchItemsUseCaseTrait + Send + Sync + 'static,
    UpdateItem: UpdateItemUseCaseTrait + Send + Sync + 'static,
    UpdateItemInstance: UpdateItemInstanceUseCaseTrait + Send + Sync + 'static,
{
    pub(super) async fn delete_item_instance(
        State(presenter): State<Arc<Self>>,
        user_ctx: UserContext,
        Path(id): Path<EntityId>,
    ) -> HttpResult<serde_json::Value> {
        let input = DeleteItemInstanceInput { id: id };
        match presenter
            .delete_item_instance
            .execute(user_ctx.user_id, input)
            .await
        {
            Ok(output) => Ok(Json(serde_json::json!(output))),
            Err(e) => Err(match e {
                DeleteItemInstanceError::NotFound => {
                    HttpError::new(StatusCode::NOT_FOUND, "NOT_FOUND")
                }
                DeleteItemInstanceError::Forbidden => {
                    HttpError::new(StatusCode::FORBIDDEN, "FORBIDDEN")
                }
                DeleteItemInstanceError::Unknown(msg) => HttpError::internal(msg),
            }),
        }
    }
}
