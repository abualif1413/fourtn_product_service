use std::{env, time::Duration};

use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

async fn pg_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set or configured in ENV or environment variable");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .connect(&database_url)
        .await?;

    Ok(pool)
}

pub async fn app_state() -> Result<AppState, sqlx::Error> {
    Ok(AppState {
        db: pg_pool().await?,
    })
}
