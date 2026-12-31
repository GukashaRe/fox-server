use crate::utils::UserIP;
use actix_web::{HttpResponse, get, post};

use crate::api_interface::request::AddQQBlackListSingle;
use crate::api_interface::respond::{QQRespond, RespondRoot};
use crate::utils::code::{NOTFOUND, OK};
use actix_web::error::{ErrorServiceUnavailable, ErrorUnauthorized};
use actix_web::web::{Data, Json, Query};
use actix_web::{Error, error::ErrorInternalServerError};
use chrono::{NaiveDateTime, TimeZone, Utc};
use log::debug;
use serde::Deserialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct BlacklistQuery {
    /// QQ 号
    pub qq: i64,
}

#[get("/api/get_blacklist")]
pub async fn get_blocklist_qq_user_id(
    user_ip: UserIP,
    query: Query<BlacklistQuery>,
    database: Data<PgPool>,
) -> Result<HttpResponse, Error> {
    let ip = user_ip.0;

    let result = sqlx::query(
        "SELECT record_id, first_record_time \
         FROM group_blacklist WHERE user_id = $1",
    )
    .bind(query.qq)
    .fetch_optional(database.get_ref())
    .await
    .map_err(ErrorInternalServerError)?;

    debug!("{:?}", result);

    let resp = match result {
        Some(data) => RespondRoot {
            code: OK,
            message: String::new(),
            data: Some(QQRespond {
                record_id: data.get::<Uuid, _>("record_id").to_string(),
                is_group_blacklist: true,
                record_time: Utc
                    .from_utc_datetime(&data.get::<NaiveDateTime, _>("first_record_time")),
            }),
            user_ip: ip,
        },
        None => RespondRoot {
            code: NOTFOUND,
            message: "not found".to_string(),
            data: None,
            user_ip: ip,
        },
    };

    Ok(HttpResponse::Ok().json(resp))
}

#[post("/api/add_blacklist_user")]
pub async fn post_blacklist_user(
    user_ip: UserIP,
    database: Data<PgPool>,
    request_data: Json<AddQQBlackListSingle>,
) -> Result<HttpResponse, Error> {
    if request_data.access_token.is_empty() {
        return Err(ErrorUnauthorized("未提供有效的访问令牌"));
    }
    let token_row = sqlx::query(
        "SELECT token_uuid \
         FROM access_token \
         WHERE token = $1 AND enabled = true \
           AND (not_after IS NULL OR not_after > now())",
    )
    .bind(&request_data.access_token)
    .fetch_optional(database.get_ref())
    .await
    .map_err(ErrorInternalServerError)?;

    let token_uuid = match token_row {
        Some(r) => r.get::<Uuid, _>("token_uuid"),
        None => return Ok(HttpResponse::Unauthorized().finish()),
    };

    // 2. 插入黑名单（重复 QQ 走 ON CONFLICT DO NOTHING，不报错）
    let recorder = format!("token:{}", token_uuid);
    let inserted = sqlx::query(
        "INSERT INTO group_blacklist (user_id, recorder) \
         VALUES ($1, $2) \
         ON CONFLICT (user_id) DO NOTHING \
         RETURNING record_id, first_record_time",
    )
    .bind(request_data.user_id)
    .bind(&recorder)
    .fetch_optional(database.get_ref())
    .await
    .map_err(ErrorInternalServerError)?;

    let resp = match inserted {
        Some(r) => RespondRoot {
            code: OK,
            message: "added".to_string(),
            data: Some(QQRespond {
                record_id: r.get::<Uuid, _>("record_id").to_string(),
                is_group_blacklist: true,
                record_time: Utc.from_utc_datetime(&r.get::<NaiveDateTime, _>("first_record_time")),
            }),
            user_ip: user_ip.0,
        },
        None => RespondRoot {
            code: OK,
            message: "already exists".to_string(),
            data: None,
            user_ip: user_ip.0,
        },
    };

    Ok(HttpResponse::Ok().json(resp))
}

#[post("/api/")]
pub async fn todo() -> Result<HttpResponse, Error> {
    Err(ErrorServiceUnavailable("施工中"))
}