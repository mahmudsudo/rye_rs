use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};
use crate::config::DatabaseConfig;

pub type DbPool = Pool<Postgres>;

pub async fn connect(config: &DatabaseConfig) -> Result<DbPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.url)
        .await
}
