use common::{DbMigration, MigrateFuture};
use sqlx::PgPool;

pub struct ItemMigration;

impl DbMigration for ItemMigration {
    fn migrate<'a>(&'a self, pool: &'a PgPool) -> MigrateFuture<'a> {
        Box::pin(async move {
            sqlx::query(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/db/migrations/0001_create_item.sql"
            )))
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
            Ok(())
        })
    }
}

pub struct ItemInstanceMigration;

impl DbMigration for ItemInstanceMigration {
    fn migrate<'a>(&'a self, pool: &'a PgPool) -> MigrateFuture<'a> {
        Box::pin(async move {
            sqlx::query(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/db/migrations/0002_create_item_instance.sql"
            )))
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
            Ok(())
        })
    }
}

pub struct RecipeMigration;

impl DbMigration for RecipeMigration {
    fn migrate<'a>(&'a self, pool: &'a PgPool) -> MigrateFuture<'a> {
        Box::pin(async move {
            sqlx::query(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/db/migrations/0003_create_recipe.sql"
            )))
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
            Ok(())
        })
    }
}

pub fn all_migrations() -> Vec<Box<dyn DbMigration>> {
    vec![
        Box::new(ItemMigration),
        Box::new(ItemInstanceMigration),
        Box::new(RecipeMigration),
    ]
}
