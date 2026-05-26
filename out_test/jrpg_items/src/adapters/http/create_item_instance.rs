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
pub(super) struct CreateItemInstanceBody {
    pub consumable_effect: String,
    pub damage_type: String,
    pub equipment_slot: String,
    pub item_id: EntityId,
    pub item_type: String,
    pub max_attack: i64,
    pub max_defense: i64,
    pub max_hp: i64,
    pub max_magic_attack: i64,
    pub max_speed: i64,
    pub max_stack: i64,
    pub min_attack: i64,
    pub min_defense: i64,
    pub min_hp: i64,
    pub min_magic_attack: i64,
    pub min_speed: i64,
    pub quantity: i64,
    pub rarity: String,
    pub sell_price: i64,
    pub stackable: bool,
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
    pub(super) async fn create_item_instance(
        State(presenter): State<Arc<Self>>,
        user_ctx: UserContext,
        Path(inventory_id): Path<EntityId>,
        Json(body): Json<CreateItemInstanceBody>,
    ) -> HttpResult<serde_json::Value> {
        let input = CreateItemInstanceInput {
            consumable_effect: body.consumable_effect,
            damage_type: body.damage_type,
            equipment_slot: body.equipment_slot,
            inventory_id: inventory_id,
            item_id: body.item_id,
            item_type: body.item_type,
            max_attack: body.max_attack,
            max_defense: body.max_defense,
            max_hp: body.max_hp,
            max_magic_attack: body.max_magic_attack,
            max_speed: body.max_speed,
            max_stack: body.max_stack,
            min_attack: body.min_attack,
            min_defense: body.min_defense,
            min_hp: body.min_hp,
            min_magic_attack: body.min_magic_attack,
            min_speed: body.min_speed,
            owner_id: user_ctx.user_id,
            quantity: body.quantity,
            rarity: body.rarity,
            sell_price: body.sell_price,
            stackable: body.stackable,
        };
        match presenter
            .create_item_instance
            .execute(user_ctx.user_id, input)
            .await
        {
            Ok(output) => Ok(Json(serde_json::json!(output))),
            Err(e) => Err(match e {
                CreateItemInstanceError::Forbidden => {
                    HttpError::new(StatusCode::FORBIDDEN, "FORBIDDEN")
                }
                CreateItemInstanceError::Unknown(msg) => HttpError::internal(msg),
            }),
        }
    }
}
