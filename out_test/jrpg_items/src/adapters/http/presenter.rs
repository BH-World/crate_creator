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
use axum::{
    Router,
    routing::{delete, get, patch, post},
};
use common::HttpPresenter;
use std::sync::Arc;

pub struct JrpgItemsHttpPresenter<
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
> where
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
    pub create_item: CreateItem,
    pub create_item_instance: CreateItemInstance,
    pub delete_item: DeleteItem,
    pub delete_item_instance: DeleteItemInstance,
    pub get_item: GetItem,
    pub get_item_instance: GetItemInstance,
    pub get_recipe: GetRecipe,
    pub list_item_instances: ListItemInstances,
    pub list_items: ListItems,
    pub search_items: SearchItems,
    pub update_item: UpdateItem,
    pub update_item_instance: UpdateItemInstance,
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
    pub fn new(
        create_item: CreateItem,
        create_item_instance: CreateItemInstance,
        delete_item: DeleteItem,
        delete_item_instance: DeleteItemInstance,
        get_item: GetItem,
        get_item_instance: GetItemInstance,
        get_recipe: GetRecipe,
        list_item_instances: ListItemInstances,
        list_items: ListItems,
        search_items: SearchItems,
        update_item: UpdateItem,
        update_item_instance: UpdateItemInstance,
    ) -> Self {
        Self {
            create_item,
            create_item_instance,
            delete_item,
            delete_item_instance,
            get_item,
            get_item_instance,
            get_recipe,
            list_item_instances,
            list_items,
            search_items,
            update_item,
            update_item_instance,
        }
    }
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
> HttpPresenter
    for JrpgItemsHttpPresenter<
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
    fn router(self: Arc<Self>) -> Router {
        Router::new()
            .route("/", get(Self::list_items))
            .route("/", post(Self::create_item))
            .route("/instances/{id}", patch(Self::update_item_instance))
            .route("/instances/{id}", get(Self::get_item_instance))
            .route("/instances/{id}", delete(Self::delete_item_instance))
            .route(
                "/inventories/{inventory_id}/instances",
                post(Self::create_item_instance),
            )
            .route(
                "/inventories/{inventory_id}/instances",
                get(Self::list_item_instances),
            )
            .route("/recipes/{id}", get(Self::get_recipe))
            .route("/search/{query}", get(Self::search_items))
            .route("/{id}", get(Self::get_item))
            .route("/{id}", delete(Self::delete_item))
            .route("/{id}", patch(Self::update_item))
            .with_state(self)
    }
}
