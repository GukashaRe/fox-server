#![allow(dead_code)]
use sqlx::PgPool;

#[allow(dead_code)]
pub struct AppStates {
    pub database: PgPool,
}

impl AppStates {
    pub async fn new(dburl: &str) -> Self {
        Self {
            database: PgPool::connect(dburl).await.unwrap(),
        }
    }
}
