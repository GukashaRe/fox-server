use crate::ApiError;
use crate::*;
use actix_web::web::{BytesMut, Data, Payload};
use actix_web::{HttpResponse, Responder, post};
use chrono::Local;
use futures_util::StreamExt;
use log::{debug, info};
use reqwest::Request;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query};

#[derive(Deserialize, Debug, Default, Serialize, Clone)]
struct BaduserRequest {
    uid: i64,
    reason: String,
    linked_uids: Option<Vec<i64>>,
    access_key: String,
}

use sqlx::Error as SqlxError;

#[post("/api/v1/group/_debug/napcat/post_msg")]
async fn receive_stream(mut payload: Payload, http_request: HttpRequest) -> impl Responder {
    let mut body = BytesMut::new();
    let header = http_request.headers();
    info!("{}", "-".repeat(50));
    for (hn, hv) in header {
        info!("| header - {} | header-v - {:?} |", hn, hv)
    }
    info!("{}", "-".repeat(50));
    while let Some(chunk) = payload.next().await {
        match chunk {
            Ok(bytes) => body.extend_from_slice(&bytes),
            Err(e) => return HttpResponse::BadRequest().body(format!("读取错误: {}", e)),
        };
    }
    let text = String::from_utf8(body.to_vec()).unwrap_or_default();
    HttpResponse::Ok().body(text)
}

#[post("/api/v1/group/add_bad_user")]
pub async fn add_new_baduser(
    pool: Data<PgPool>,
    user_data: Json<BaduserRequest>,
) -> Result<impl Responder, ApiError> {
    let data = user_data.into_inner();
    let database = pool.get_ref();
    let key = "esmqKmisOOpeUbii901".to_string();

    // 验证密钥
    if data.access_key != key {
        return Ok(HttpResponse::Forbidden().body("Auth Fail"));
    }

    // 检查用户是否已存在
    let exists: Option<bool> = query("SELECT EXISTS(SELECT 1 FROM group_bad_user WHERE qid = $1)")
        .bind(data.uid)
        .fetch_one(database)
        .await
        .map(|row| row.get(0))
        .unwrap_or(Some(false));

    if exists == Some(true) {
        return Ok(HttpResponse::Conflict().body("User already exists in blacklist"));
    }

    // 插入新记录
    let insert_result =
        query("INSERT INTO group_bad_user(qid, reason, time_stamp) VALUES ($1, $2, $3)")
            .bind(data.uid)
            .bind(data.reason)
            .bind(Local::now().naive_local())
            .execute(database)
            .await;

    match insert_result {
        Ok(_) => Ok(HttpResponse::Created().json(json!({
            "code": 201,
            "message": "User added successfully"
        }))),
        Err(SqlxError::Database(ref e)) if e.constraint().is_some() => {
            // 唯一约束冲突（重复插入）
            eprintln!("Duplicate entry for qid: {}", data.uid);
            Ok(HttpResponse::Conflict().body("User already exists in blacklist"))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Err(ApiError::DatabaseError)
        }
    }
}
