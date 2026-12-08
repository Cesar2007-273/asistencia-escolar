use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

/// Crea el pool de conexiones con PostgreSQL optimizado para alta concurrencia.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(30)
        .min_connections(4)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .connect(database_url)
        .await
}
