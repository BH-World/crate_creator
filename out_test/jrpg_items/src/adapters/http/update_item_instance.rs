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

#[derive(serde::Deserialize)]
pub(super) struct UpdateItemInstanceBody {
    pub attack: i64,
    pub defense: i64,
    pub durability: i64,
    pub equipped: bool,
    pub hp: i64,
    pub inventory_id: EntityId,
    pub item_id: EntityId,
    pub magic_attack: i64,
    pub quality: i64,
    pub quantity: i64,
    pub rolled_at: String,
    pub speed: i64,
}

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
    pub(super) async fn update_item_instance(
        State(presenter): State<Arc<Self>>,
        user_ctx: UserContext,
        Path(id): Path<EntityId>,
        Json(body): Json<UpdateItemInstanceBody>,
    ) -> HttpResult<serde_json::Value> {
        let input = UpdateItemInstanceInput {
            attack: body.attack,
            defense: body.defense,
            durability: body.durability,
            equipped: body.equipped,
            hp: body.hp,
            id: id,
            inventory_id: body.inventory_id,
            item_id: body.item_id,
            magic_attack: body.magic_attack,
            owner_id: user_ctx.user_id,
            quality: body.quality,
            quantity: body.quantity,
            rolled_at: body.rolled_at,
            speed: body.speed,
        };
        match presenter
            .update_item_instance
            .execute(user_ctx.user_id, input)
            .await
        {
            Ok(output) => Ok(Json(serde_json::json!(output))),
            Err(e) => Err(match e {
                UpdateItemInstanceError::NotFound => {
                    HttpError::new(StatusCode::NOT_FOUND, "NOT_FOUND")
                }
                UpdateItemInstanceError::Forbidden => {
                    HttpError::new(StatusCode::FORBIDDEN, "FORBIDDEN")
                }
                UpdateItemInstanceError::Unknown(msg) => HttpError::internal(msg),
            }),
        }
    }
}
