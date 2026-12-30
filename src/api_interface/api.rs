use crate::utils::UserIP;
use actix_web::{HttpResponse, get, post};
use std::ops::Deref;

use crate::api_interface::request::AddQQBlackListSingle;
use crate::api_interface::respond::{QQRespond, RespondRoot};
use crate::utils::code::{NOTFOUND, OK};
use actix_web::web::{Data, Json, Query};
use actix_web::{Error, error::ErrorInternalServerError};
use actix_web::error::ErrorUnauthorized;
use chrono::{NaiveDateTime, TimeZone, Utc};
use log::debug;
use serde::Deserialize;
use sqlx::{PgPool, Row};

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
    let db = database.into_inner();
    let ip = user_ip.0;
    let result =
        sqlx::query("SELECT record_id,first_record_time FROM group_blacklist WHERE user_id = $1")
            .bind(query.qq)
            .fetch_optional(db.deref())
            .await
            .map_err(ErrorInternalServerError)?;
    debug!("{:?}", result);
    let resp = match result {
        Some(data) => RespondRoot {
            code: OK,
            message: String::new(),
            data: Some(QQRespond {
                record_id: data.get::<uuid::Uuid, _>("record_id").to_string(),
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
    Ok(HttpResponse::InternalServerError().body("未实现"))
}
