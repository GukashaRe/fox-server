use crate::ApiError;
use crate::*;
use actix_web::web::{BytesMut, Data, Json, Payload};
use actix_web::{HttpResponse, Responder, post};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::{Duration, Local, Utc};
use futures_util::StreamExt;
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query};

// ========== 原有的结构体 ==========
#[derive(Deserialize, Debug, Default, Serialize, Clone)]
struct BaduserRequest {
    uid: i64,
    reason: String,
    linked_uids: Option<Vec<i64>>,
    access_key: String,
}

// ========== 新增：注册请求结构体 ==========
#[derive(Deserialize, Debug)]
struct RegisterRequest {
    u_name: String,
    password: String,
}

// ========== 新增：登录请求结构体 ==========
#[derive(Deserialize, Debug)]
struct LoginRequest {
    u_name: String,
    password: String,
}

// ========== 新增：登录响应结构体 ==========
#[derive(Serialize)]
struct LoginResponse {
    code: i32,
    message: String,
    token: Option<String>,
    token_expired: Option<i64>,
}

// ========== JWT Claims ==========
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String, // 用户名
    exp: usize,  // 过期时间戳
    iat: usize,  // 签发时间戳
}

// JWT 密钥（生产环境建议从配置文件或环境变量读取）
const JWT_SECRET: &str = "s56vffWkXrlNlTeqOQkqKHZWPvHsEfduzxiAc6p7AD4=";

// ========== 原有的接口 ==========
use sqlx::Error as SqlxError;

#[post("/api/v1/group/_debug/napcat/post_msg")]
async fn receive_stream(mut payload: Payload, http_request: HttpRequest) -> impl Responder {
    let mut body = BytesMut::new();
    let header = http_request.headers();
    println!("{}", "-".repeat(50));
    for (hn, hv) in header {
        println!("| header - {} | header-v - {:?} |", hn, hv)
    }
    println!("{}", "-".repeat(50));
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
            eprintln!("Duplicate entry for qid: {}", data.uid);
            Ok(HttpResponse::Conflict().body("User already exists in blacklist"))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Err(ApiError::DatabaseError)
        }
    }
}

// ========== 新增：用户注册 API ==========
#[post("/api/v1/user/register")]
pub async fn user_register(
    pool: Data<PgPool>,
    user_data: Json<RegisterRequest>,
) -> Result<impl Responder, ApiError> {
    let data = user_data.into_inner();
    let database = pool.get_ref();

    // 1. 检查用户名是否已存在
    let exists: Option<bool> = query("SELECT EXISTS(SELECT 1 FROM api_user WHERE u_name = $1)")
        .bind(&data.u_name)
        .fetch_one(database)
        .await
        .map(|row| row.get(0))
        .map_err(|_| ApiError::DatabaseError)?;

    if exists == Some(true) {
        return Ok(HttpResponse::Conflict().json(json!({
            "code": 409,
            "message": "Username already exists"
        })));
    }

    // 2. 哈希密码
    let hashed_password =
        hash(&data.password, DEFAULT_COST).map_err(|_| ApiError::InternalError)?;

    // 3. 插入新用户（token 和 token_expired 初始为 NULL）
    let insert_result =
        query("INSERT INTO api_user(u_name, u_hashed_passwd, u_is_banned) VALUES ($1, $2, $3)")
            .bind(&data.u_name)
            .bind(&hashed_password)
            .bind(false) // 新用户默认未封禁
            .execute(database)
            .await;

    match insert_result {
        Ok(_) => Ok(HttpResponse::Created().json(json!({
            "code": 201,
            "message": "User registered successfully",
            "username": data.u_name
        }))),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Err(ApiError::DatabaseError)
        }
    }
}

// ========== 新增：用户登录 API ==========
#[post("/api/v1/user/login")]
pub async fn user_login(
    pool: Data<PgPool>,
    login_data: Json<LoginRequest>,
) -> Result<impl Responder, ApiError> {
    let data = login_data.into_inner();
    let database = pool.get_ref();

    // 1. 查询用户
    let user = query("SELECT u_name, u_hashed_passwd, u_is_banned FROM api_user WHERE u_name = $1")
        .bind(&data.u_name)
        .fetch_optional(database)
        .await
        .map_err(|_| ApiError::DatabaseError)?;

    let (username, hashed_password, is_banned) = match user {
        Some(row) => {
            let name: String = row.get(0);
            let pass: String = row.get(1);
            let banned: bool = row.get(2);
            (name, pass, banned)
        }
        None => {
            return Ok(HttpResponse::Unauthorized().json(json!({
                "code": 401,
                "message": "Invalid username or password"
            })));
        }
    };

    // 2. 检查是否被封禁
    if is_banned {
        return Ok(HttpResponse::Forbidden().json(json!({
            "code": 403,
            "message": "User is banned"
        })));
    }

    // 3. 验证密码
    let password_valid =
        verify(&data.password, &hashed_password).map_err(|_| ApiError::InternalError)?;

    if !password_valid {
        return Ok(HttpResponse::Unauthorized().json(json!({
            "code": 401,
            "message": "Invalid username or password"
        })));
    }

    // 4. 生成 JWT token（3天有效期）
    let expiration = Utc::now() + Duration::days(3);
    let token_expired = expiration.timestamp();

    let claims = Claims {
        sub: username.clone(),
        exp: token_expired as usize,
        iat: Utc::now().timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET.as_ref()),
    )
    .map_err(|_| ApiError::InternalError)?;

    // 5. 更新数据库中的 token 字段
    let update_result =
        query("UPDATE api_user SET u_token = $1, u_token_expired = $2 WHERE u_name = $3")
            .bind(&token)
            .bind(token_expired)
            .bind(&username)
            .execute(database)
            .await;

    match update_result {
        Ok(_) => Ok(HttpResponse::Ok().json(LoginResponse {
            code: 200,
            message: "Login successful".to_string(),
            token: Some(token),
            token_expired: Some(token_expired),
        })),
        Err(e) => {
            eprintln!("Database error when updating token: {}", e);
            Err(ApiError::DatabaseError)
        }
    }
}
