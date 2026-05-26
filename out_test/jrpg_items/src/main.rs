use std::sync::Arc;

use auth::{AuthHttpPresenter, AuthService};
use common::{HttpPresenter, SQLConnector, run_migrations};
use jrpg_items::adapters::http::presenter::JrpgItemsHttpPresenter;
use jrpg_items::applications::{
    CreateItemInstanceUseCase, CreateItemUseCase, DeleteItemInstanceUseCase, DeleteItemUseCase,
    GetItemInstanceUseCase, GetItemUseCase, GetRecipeUseCase, ListItemInstancesUseCase,
    ListItemsUseCase, SearchItemsUseCase, UpdateItemInstanceUseCase, UpdateItemUseCase,
};
use jrpg_items::domains::{DomainActionPermission, DomainTargetPermission};
use jrpg_items::infrastructures::storage::psql::all_migrations;
use jrpg_items::infrastructures::storage::psql::{
    PostgresItemInstanceStorage, PostgresItemStorage, PostgresRecipeStorage,
};
use user::{UserService, UserStorage};
use user_permission::{PermissionStorage, UserPermissionService};

fn init_env() -> std::collections::HashMap<&'static str, String> {
    let mut values = std::collections::HashMap::new();
    values.insert(
        "APP_HOST",
        std::env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
    );
    values.insert(
        "APP_PORT",
        std::env::var("APP_PORT").unwrap_or_else(|_| "3000".to_string()),
    );
    values.insert(
        "DATABASE_URL",
        std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/postgres".to_string()),
    );
    values
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let env_values = init_env();

    let host = env_values
        .get("APP_HOST")
        .cloned()
        .unwrap_or_else(|| "0.0.0.0".to_string());
    let port = env_values
        .get("APP_PORT")
        .cloned()
        .unwrap_or_else(|| "3000".to_string());
    let address = format!("{}:{}", host, port);

    let database_url = env_values
        .get("DATABASE_URL")
        .cloned()
        .expect("DATABASE_URL is required to initialize storage");
    let db = SQLConnector::connect(&database_url)
        .await
        .expect("Failed to connect to database");
    let migrations = all_migrations();
    run_migrations(db.pool(), &migrations)
        .await
        .expect("Failed to run migrations");
    let item_storage = PostgresItemStorage::new(db.clone());
    let item_instance_storage = PostgresItemInstanceStorage::new(db.clone());
    let recipe_storage = PostgresRecipeStorage::new(db.clone());
    let permission_storage =
        PermissionStorage::<DomainTargetPermission, DomainActionPermission>::new(db.clone());
    let permission_service = UserPermissionService::new(permission_storage);
    let user_storage = UserStorage::new(db.clone());
    let user_service = UserService::new(user_storage);
    let auth_service = AuthService::new(user_service);
    let auth_presenter = Arc::new(AuthHttpPresenter::new(auth_service));
    let create_item = CreateItemUseCase::new(item_storage.clone(), permission_service.clone());
    let create_item_instance =
        CreateItemInstanceUseCase::new(item_instance_storage.clone(), permission_service.clone());
    let delete_item = DeleteItemUseCase::new(item_storage.clone(), permission_service.clone());
    let delete_item_instance =
        DeleteItemInstanceUseCase::new(item_instance_storage.clone(), permission_service.clone());
    let get_item = GetItemUseCase::new(item_storage.clone(), permission_service.clone());
    let get_item_instance =
        GetItemInstanceUseCase::new(item_instance_storage.clone(), permission_service.clone());
    let get_recipe = GetRecipeUseCase::new(recipe_storage.clone(), permission_service.clone());
    let list_item_instances =
        ListItemInstancesUseCase::new(item_instance_storage.clone(), permission_service.clone());
    let list_items = ListItemsUseCase::new(item_storage.clone(), permission_service.clone());
    let search_items = SearchItemsUseCase::new(item_storage.clone(), permission_service.clone());
    let update_item = UpdateItemUseCase::new(item_storage.clone(), permission_service.clone());
    let update_item_instance =
        UpdateItemInstanceUseCase::new(item_instance_storage.clone(), permission_service.clone());
    let presenter = Arc::new(JrpgItemsHttpPresenter::new(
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
    ));
    let app = presenter.router();
    let app = app.merge(auth_presenter.router());

    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("Failed to bind to address");

    println!("HTTP server running on {}", address);

    axum::serve(listener, app)
        .await
        .expect("Failed to start HTTP server");
}
