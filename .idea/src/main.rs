mod abuseipdb_type;
mod api;
mod logger;
pub mod middleware;
mod req_limiter;

use actix_web::web::Data;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, web};
use ron::ser::PrettyConfig;
use serde::Serialize;
use serde_json::json;
use sqlx::{PgPool, Row, postgres::PgPoolOptions, query};
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

use crate::api::fuck_you_nimasile_caonima;
use std::panic::set_hook;
use tokio::sync::OnceCell;
use tokio::sync::RwLock as TokioRwLock;

// 自定义错误类型
#[derive(Error, Debug)]
#[allow(dead_code)]
enum ApiError {
    #[error("参数填错了呢，再仔细检查一下吧: {0}")]
    ValidationError(String),

    #[error("数据库错误")]
    DatabaseError,

    #[error("该服务暂不可用")]
    ServiceNotAvaliable,

    #[error("找不到请求的服务")]
    ServiceNotFound,
}

impl actix_web::error::ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::ValidationError(msg) => HttpResponse::BadRequest().json(json!({
                "code": 400,
                "message": msg,
                "data": null
            })),

            ApiError::DatabaseError => HttpResponse::InternalServerError().json(json!({
                "code": 500,
                "message": "数据库说他出了点小问题，如果可以的话试着联系那只狐狸？",
                "data": null
            })),

            ApiError::ServiceNotAvaliable => HttpResponse::ServiceUnavailable().json(json!(
                {
                    "code":10005,
                    "message": "服务不可用，要不试试别的？",
                    "data":null
                }
            )),
            ApiError::ServiceNotFound => HttpResponse::ServiceUnavailable().json(json!(
                {
                    "code":10404,
                    "message": "我没找到这个服务，也许他并不存在——oh no原来被狐狸吃掉了啊",
                    "data":null
                }
            )),
        }
    }
}

fn parse_uid(uid_str: &str) -> Result<u32, ApiError> {
    uid_str
        .parse::<u32>()
        .map_err(|_| ApiError::ValidationError(format!("UID '{}' 必须是有效的数字", uid_str)))
}

#[derive(Serialize, Debug)]
struct BlacklistResponse {
    exists: bool,
    qq: Option<i64>,
    is_parent_uid: Option<bool>,
    reason: Option<String>,
    linked_uids: Option<Vec<i64>>,
}

#[derive(Serialize, Debug)]
struct ApiResponse<T> {
    code: u16,
    message: String,
    data: T,
}

async fn init_db_pool() -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(15)
        .max_lifetime(Duration::from_secs(20))
        .idle_timeout(Duration::from_secs(30))
        .connect(
            &env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgresql://foxapi:whitefox112@localhost:5432/api".to_string()
            }),
        )
        .await
}

async fn init_ipdb_pool() -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(15)
        .max_lifetime(Duration::from_secs(20))
        .idle_timeout(Duration::from_secs(30))
        .connect(&env::var("DATABASE_URL_IP").unwrap_or_else(|_| {
            "postgresql://postgres:whitefox112@localhost:5432/blacklist_db".to_string()
        }))
        .await
}

#[get("/api/v1/group/blacklist/{uid}")]
async fn get_cloud_groupblacklist(
    path: web::Path<String>,
    pool: Data<PgPool>,
    req: HttpRequest,
) -> Result<impl Responder, ApiError> {
    tokio::spawn(req_limiter::cleanup_task());
    let uid_str = path.into_inner();
    let uid = parse_uid(&uid_str)?;

    // ✅ 核心修改：使用 ANY(linked_qids) 检查关联账号
    let blacklist_info = check_blacklist(uid, pool.get_ref()).await.map_err(|e| {
        eprintln!("数据库查询错误: {:?}", e);
        ApiError::DatabaseError
    })?;
    let _bad_isp_list: Vec<String> = Vec::new();
    let response = ApiResponse {
        code: 200,
        message: "查询成功".to_string(),
        data: blacklist_info,
    };
    match req.headers().get("Accept") {
        Some(header) if header == "application/ron" => {
            let resu = ron::ser::to_string_pretty(&response, PrettyConfig::default());
            Ok(HttpResponse::Ok().body(resu.unwrap()))
        }
        _ => Ok(HttpResponse::Ok().json(response)),
    }
}

async fn check_blacklist(uid: u32, pool: &PgPool) -> Result<BlacklistResponse, sqlx::Error> {
    // 使用 OR $1 = ANY(linked_qids) 检查关联账号
    match query("SELECT qid, reason,linked_qids FROM group_bad_user WHERE qid = $1 OR $1 = ANY(linked_qids)")
			.bind(uid as i64)
			.fetch_optional(pool)
			.await?
		{
			Some(row) => {
				let qq: i64 = row.get("qid");
				let reason: String = row.get("reason");
				let linked_gids: Vec<i64> = row.get("linked_qids");
				let is_in_linked = linked_gids.contains(&(uid as i64));
				Ok(BlacklistResponse {
					exists: true,
					qq: Some(qq),
					reason: Some(reason),
					linked_uids: Some(linked_gids),
					is_parent_uid: Some(is_in_linked)
				})
			}
			None => Ok(BlacklistResponse {
				exists: false,
				qq: None,
				reason: None,
				linked_uids: None,
				is_parent_uid: None
			}),
		}
}

const TIMER: OnceCell<()> = OnceCell::const_new();
static CACHEMAP: OnceCell<TokioRwLock<HashMap<String, bool>>> = OnceCell::const_new();

async fn init_cache() {
    CACHEMAP
        .get_or_init(|| async { TokioRwLock::new(HashMap::new()) })
        .await;
}

async fn start_timer() {
    TIMER
        .get_or_init(|| async {
            let _ = tokio::spawn(fuck_you_nimasile_caonima());
        })
        .await;
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    start_timer().await;
    init_cache().await;
    let pool = init_db_pool().await.expect("数据库连接失败");
    let ipspool = init_ipdb_pool().await.expect("ip数据库连接失败！");
    tokio::spawn(middleware::sync_blacklist_task(Arc::new(ipspool.clone())));
    set_hook(Box::new(|panic_info| {
        let location = panic_info.location().unwrap();
        let msg = match panic_info.payload().downcast_ref::<&str>() {
            Some(s) => *s,
            None => "未知错误",
        };
        eprintln!(
            "【全局监控】线程 '{}' 在 {} 崩溃: {}",
            std::thread::current().name().unwrap_or("unknown"),
            location,
            msg
        );
    }));
    HttpServer::new(move || {
        App::new()
            .wrap(
                middleware::IpDatabase::new(Arc::new(ipspool.clone())).with_trusted_range(vec![
                    "192.168.0.0/16".parse().unwrap(),
                    "116.1.0.0/16".parse().unwrap(),
                    "180.0.0.0/8".parse().unwrap(),
                ]),
            )
            .app_data(Data::new(pool.clone()))
            .service(get_cloud_groupblacklist)
            .service(api::add_new_baduser)
    })
    .bind(("127.0.0.1", 10000))?
    .run()
    .await
}
