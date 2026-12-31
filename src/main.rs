pub mod api_interface;
pub mod middleware;
mod states;
pub mod utils;

use crate::api_interface::api::get_blocklist_qq_user_id;
use crate::middleware::GukashaService;
use actix_cors::Cors;
use actix_web::middleware::Logger;
use actix_web::web::Data;
use actix_web::{App, HttpServer};
use anyhow::Result;
use dotenvy::dotenv;
use log::info;
use sqlx::{PgPool, Pool, Postgres};

#[tokio::main]
async fn main() {
    dotenv().unwrap();
    // 1. 建连接池
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL 必须设置");
    let pool = PgPool::connect(&database_url)
        .await
        .expect("连接数据库失败");

    // 2. ★ 自动执行迁移（把 migrations/ 里没跑过的跑掉）
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("执行数据库迁移失败");

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    run(pool).await.unwrap();
}

async fn run(pool: Pool<Postgres>) -> Result<()> {
    info!("服务启动中...");
    let pool = Data::new(pool);
    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_header()
            .allow_any_method();
        App::new()
            .wrap(GukashaService)
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(pool.clone())
            .service(get_blocklist_qq_user_id)
    })
    .bind("127.0.0.1:9090")?
    .run()
    .await?;
    Ok(())
}
