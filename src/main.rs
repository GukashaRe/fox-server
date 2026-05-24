mod abuseipdb_type;
mod api;
pub mod eo_log;
mod logger;
pub mod middleware;
mod req_limiter;

use actix_web::web::{Data, Json};
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, http, post, web};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgPool, Row, postgres::PgPoolOptions, query};
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

use crate::api::{receive_stream, user_login, user_register};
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
    #[error("服务器内部错误")]
    InternalError,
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
            ApiError::ServiceNotFound => HttpResponse::NotFound().json(json!(
                {
                    "code":10404,
                    "message": "我没找到这个服务，也许他并不存在——oh no原来被狐狸吃掉了啊",
                    "data":null
                }
            )),
            ApiError::InternalError => HttpResponse::InternalServerError().json(json!(
                                {
                    "code":10500,
                    "message": "狐务器遇到未知问题",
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
    record_id: Option<i32>,
    sql_ms: u128,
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

#[get("/")]
async fn root_handle_() -> Result<impl Responder, ApiError> {
    Ok(HttpResponse::PermanentRedirect()
        .append_header((http::header::LOCATION, "https://wfgukasha.club"))
        .finish())
}

#[derive(Default, Serialize, Debug, Deserialize, Clone)]
struct StudentInfo {
    student_name: String,          // 猫川，御馔津，一反木绵...
    student_class: String,         // 24关贸x班
    parent_name: String,           // 家长姓名
    parent_gender: Option<String>, // "father" / "mother" / None
    start_date: String,            // 2024-09-30
    end_date: String,              // 2024-10-07
    address: String,               // 家庭地址
    holiday_name: String,
}

#[post("/api/v1/holiday/generate_leave_message")]
async fn gen_glm(data: Json<StudentInfo>) -> impl Responder {
    let info = data.into_inner();

    // 1. 格式化日期（把 2024-09-30 变成 2024年9月30日）
    let start_fmt = format_date(&info.start_date);
    let end_fmt = format_date(&info.end_date);

    // 2. 判断家长称呼
    let parent_title = match info.parent_gender.as_deref() {
        Some("father") => "父亲",
        Some("mother") => "母亲",
        _ => infer_parent_title(&info.parent_name), // 用姓名推断
    };

    // 3. 拼接短信（模板B）
    let sms_content = format!(
        "我是{}{}的{}，我已同意{}于{}至{}{}回家，家庭地址为：{}，我已提醒{}，注意人身、财产安全并且知晓离校外出的风险，外出期间发生的情况由家长和学生本人承担，我将监督我的孩子严格遵守日程安排，遵纪守法，做好个人防护注意人身财产安全和交通安全，并保证于{}18点前按时返校",
        info.student_class,
        info.student_name,
        parent_title,
        info.student_name,
        start_fmt,
        end_fmt,
        info.holiday_name,
        info.address,
        info.student_name,
        end_fmt // 返校日期
    );

    // 4. 返回
    HttpResponse::Ok().json(json!({
        "code": 200,
        "message": "生成成功",
        "data": {
            "sms_content": sms_content,
            "student_name": info.student_name,
            "class": info.student_class
        }
    }))
}

// 辅助函数：2024-09-30 → 2024年9月30日
fn format_date(date_str: &str) -> String {
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() == 3 {
        format!("{}年{}月{}日", parts[0], parts[1], parts[2])
    } else {
        date_str.to_string()
    }
}

// 辅助函数：根据姓名推断家长称呼（简单版）
fn infer_parent_title(name: &str) -> &'static str {
    if name.ends_with('爸') || name.ends_with('父') {
        "父亲"
    } else if name.ends_with('妈') || name.ends_with('母') {
        "母亲"
    } else {
        "家长"
    }
}

#[get("/api/v0/_debug/3569d94ef7ab719a9b9ea4d147ec4347/request_headers")]
async fn get_headers(req: HttpRequest) -> impl Responder {
    let headers: HashMap<String, String> = req
        .headers()
        .iter()
        .map(|(name, value)| {
            (name.as_str().to_string(), {
                value.to_str().unwrap_or("").to_string()
            })
        })
        .collect();
    HttpResponse::Ok().json(headers)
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
    use std::time::Instant;
    let n = Instant::now();
    match query("SELECT qid, reason,linked_qids,id FROM group_bad_user WHERE qid = $1 OR $1 = ANY(linked_qids)")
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
					is_parent_uid: Some(is_in_linked),
                    sql_ms:n.elapsed().as_millis(),
                    record_id:Some(row.get::<i32,_>("id"))
				})
			}
			None => Ok(BlacklistResponse {
				exists: false,
				qq: None,
				reason: None,
				linked_uids: None,
				is_parent_uid: None,
                sql_ms:n.elapsed().as_millis(),
                record_id:None
			}),
		}
}

static CACHEMAP: OnceCell<TokioRwLock<HashMap<String, bool>>> = OnceCell::const_new();

async fn init_cache() {
    CACHEMAP
        .get_or_init(|| async { TokioRwLock::new(HashMap::new()) })
        .await;
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    init_cache().await;
    // 把 shutdown_tx 传给后台任务，让它能收到关闭信号
    env_logger::init();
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
            .service(root_handle_)
            .service(get_headers)
            .service(gen_glm)
            .service(receive_stream)
            .service(user_login)
            .service(user_register)
    })
    .bind(("127.0.0.1", 10000))?
    .run()
    .await?;
    Ok(())
}
