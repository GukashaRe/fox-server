use crate::ApiError;
use actix_web::web::Data;
use actix_web::{HttpResponse, Responder, post, web};
use chrono::{Local, Utc};
use cron::Schedule;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query};
use std::str::FromStr;

#[derive(Deserialize, Debug, Default, Serialize, Clone)]
struct BaduserRequest {
    uid: i64,
    reason: String,
    linked_uids: Option<Vec<i64>>,
    access_key: String,
}

#[post("/api/v1/group/add_bad_user")]
pub async fn add_new_baduser(
    pool: Data<PgPool>,
    user_data: web::Json<BaduserRequest>,
) -> Result<impl Responder, ApiError> {
    let data = user_data.into_inner();
    let _database = pool.get_ref();
    let key = "esmqKmisOOpeUbii901".to_string();
    if data.access_key != key {
        return Ok(HttpResponse::Forbidden().body("Auth Fail"));
    }
    let _ = query("INSERT INTO group_bad_user(qid,reason,time_stamp) VALUES ($1,$2,$3)")
        .bind(data.uid)
        .bind(data.reason)
        .bind(Local::now().naive_local())
        .execute(_database)
        .await
        .map_err(|e| {
            eprintln!("{}:{} {}", file!(), column!(), e.to_string());
            ApiError::DatabaseError
        })?;
    Ok(HttpResponse::Created().finish())
}

pub async fn fuck_you_nimasile_caonima() {
    let timer = Schedule::from_str("0 0 * * * *").unwrap();
    loop {
        let now = Utc::now();
        if let Some(sch) = timer.upcoming(Utc).take(1).next() {
            let duration = (sch - now).to_std().unwrap();
            println!("本次要休息 {} s", duration.as_secs());
            tokio::time::sleep(duration).await;
            println!(
                "报时器 - 现在是 {}",
                Local::now().format("%d/%m/%Y %H:%M:%S")
            );
        }
    }
}
