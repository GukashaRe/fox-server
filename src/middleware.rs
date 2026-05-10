use crate::CACHEMAP;
use crate::abuseipdb_type::AbuseIpDBReportRoot;
use actix_web::{
    Error,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use ratelimit::Ratelimiter;
use reqwest::Client;
use reqwest::header::HeaderMap;
use reqwest::tls::Version;
use sqlx::types::ipnetwork::IpNetwork;
use sqlx::{PgPool, Row, query};
use std::collections::HashMap;
use std::future::{Ready, ready};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;

pub struct IpDatabase {
    pool: Arc<PgPool>,
    trusted_ip_range: Vec<IpNetwork>, // 添加信任段
}

impl IpDatabase {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self {
            pool,
            trusted_ip_range: Vec::new(), // 默认空
        }
    }

    // 添加配置信任段的方法
    pub fn with_trusted_range(mut self, ranges: Vec<IpNetwork>) -> Self {
        self.trusted_ip_range = ranges;
        self
    }
}

impl<S, B> Transform<S, ServiceRequest> for IpDatabase
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = IpDatabaseMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(IpDatabaseMiddleware {
            service,
            pool: self.pool.clone(),
            limiter: Arc::new(Mutex::new(
                Ratelimiter::builder(25, Duration::from_secs(1))
                    .max_tokens(35)
                    .build()
                    .unwrap(),
            )),
            trusted_ip_range: self.trusted_ip_range.clone(), // 传下去
        }))
    }
}

pub struct IpDatabaseMiddleware<S> {
    service: S,
    pool: Arc<PgPool>,
    limiter: Arc<Mutex<Ratelimiter>>,
    trusted_ip_range: Vec<IpNetwork>,
}

impl<S> IpDatabaseMiddleware<S> {
    // 检查IP是否在信任段内
    fn is_trusted(&self, ip_str: &str) -> bool {
        if let Ok(ip) = ip_str.parse::<IpAddr>() {
            for range in &self.trusted_ip_range {
                if range.contains(ip) {
                    return true;
                }
            }
        }
        false
    }
}

impl<S, B> Service<ServiceRequest> for IpDatabaseMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let req_ref = &req;
        let limit = self.limiter.clone();
        let cli = Client::builder()
            .default_headers({
                let mut  head = HeaderMap::new();
                head.insert(
                    "Key",
                    "a050742c0a95f684cd4636d837bf034b2b6bb0d8cbca745c8a27f9a0a6167f9437b852c2b88792d5"
                        .parse()
                        .unwrap()
                );
                head
            })
            .
                timeout(Duration::from_secs(5))
            .https_only(true)
            .max_tls_version(Version::TLS_1_3)
            .build()
            .unwrap();

        let client_ip = req
            .headers()
            .get("X-Forwarded-For")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(',').next().unwrap_or(s).trim())
            .unwrap_or("0.0.0.0")
            .to_string();
        let _ip_clone = client_ip.clone();
        println!(
            "-Client IP {},path  {}",
            client_ip,
            req_ref.request().path(),
        );
        if self.is_trusted(&client_ip) {
            println!("✅ 信任IP段 {} 直接放行", client_ip);
            let fut = self.service.call(req);
            return Box::pin(async move {
                let mut res = fut.await?;
                res.headers_mut().insert(
                    "Protected-by".parse().unwrap(),
                    "GukashaWAF".parse().unwrap(),
                );
                println!("----Response sent to IP: {}", client_ip);
                Ok(res)
            });
        }

        // 以下是原代码（稍微调整缩进）
        let lim = {
            let l = limit.lock().ok().unwrap();
            l.try_wait()
        };

        let pool = self.pool.clone();
        let fut = self.service.call(req);

        Box::pin(async move {
            let is_hit_memory = {
                let is_hit_memory_guard = CACHEMAP.get().unwrap().read().await;
                is_hit_memory_guard.get(&client_ip).cloned() // 提取值，不保留引用
            };
            if let Some(s) = is_hit_memory {
                return if s {
                    println!("..Ip {} 命中于内存,放行", client_ip);
                    Ok(fut.await.unwrap())
                } else {
                    let _ = String::from("666").clone();
                    println!("..Ip {} 命中于内存,拦截", client_ip);
                    Err(actix_web::error::ErrorForbidden(
                        "IP is blacklisted-Hit By Memory",
                    ))
                };
            }
            let s = sqlx::query(
                "SELECT ip,abuse_confidence_score FROM abuseip_blacklist_full WHERE ip = $1::INET;",
            )
            .bind(&client_ip)
            .fetch_one(pool.as_ref())
            .await;

            match s {
                Ok(result) => {
                    let ip = result.get::<IpAddr, _>("ip");
                    let score = result.get::<i32, _>("abuse_confidence_score");
                    println!("---ip {} 的本地缓存记录，滥用分数为 {}", ip, score);
                    let mut mp = CACHEMAP.get().unwrap().write().await;
                    mp.insert(client_ip.clone(), false);
                    drop(mp);
                    if score > 40 {
                        return Err(actix_web::error::ErrorForbidden("IP is blacklisted"));
                    };
                }
                Err(sqlx::error::Error::RowNotFound) => {
                    match lim {
                        Ok(()) => {}
                        Err(e) => {
                            println!("!还需要 {} ms才能使用", e.as_millis());
                            sleep(e).await;
                        }
                    }
                    println!("--IP is clean?: {}", client_ip);
                    let data = cli
                        .get(format!(
                            "https://api.abuseipdb.com/api/v2/check?ipAddress={}",
                            client_ip
                        ))
                        .send()
                        .await;
                    match data {
                        Ok(respond) => {
                            let datas = respond.json::<AbuseIpDBReportRoot>().await.unwrap();
                            let ron_resp = ron::to_string(&datas);
                            println!("---API响应 {}", ron_resp.unwrap());
                            let ips = datas.data;
                            if query(
                                "INSERT INTO abuseip_blacklist_full(ip,abuse_confidence_score) VALUES ($1::INET,$2)"
                            )
                                .bind(ips.ip_address)
                                .bind(ips.abuse_confidence_score as i32)
                                .execute(pool.as_ref())
                                .await.ok().is_none() {
                                eprintln!("--数据插入出现问题 {}",file!());
                            }
                            if ips.abuse_confidence_score > 40 {
                                let mut mp = CACHEMAP.get().unwrap().write().await;
                                mp.insert(client_ip.clone(), false);
                                drop(mp);
                                return Err(actix_web::error::ErrorForbidden("IP is blacklisted"));
                            }
                        }
                        Err(e) => {
                            eprintln!("--{}:{} 请求出现问题 {}", file!(), column!(), e)
                        }
                    }
                }
                Err(e) => {
                    eprintln!("=-Database error while checking IP {}: {}", client_ip, e);
                }
            }
            let mut res = fut.await?;
            res.headers_mut().insert(
                "Protected-by".parse().unwrap(),
                "GukashaWAF".parse().unwrap(),
            );
            let mut mp = CACHEMAP.get().unwrap().write().await;
            mp.insert(client_ip.clone(), true);
            drop(mp);
            println!("----Response sent to IP: {}", client_ip);
            Ok(res)
        })
    }
}

pub async fn sync_blacklist_task(pool: Arc<PgPool>) {
    // 每 30 秒同步一次数据库中的黑名单到内存
    use tokio::time::{self, Duration};
    let mut interval = time::interval(Duration::from_hours(1));
    interval.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        let rows =
            sqlx::query("SELECT ip FROM abuseip_blacklist_full WHERE abuse_confidence_score > 40")
                .fetch_all(pool.as_ref())
                .await;
        match rows {
            Ok(ips) => {
                let count = ips.len();
                let mut new_map = HashMap::with_capacity(ips.len());
                for row in ips {
                    let ip: IpAddr = row.get("ip");
                    // 标记为 false (拦截)
                    new_map.insert(ip.to_string(), false);
                }
                println!("--后台同步完成: 已加载 {} 条黑名单到内存", count);
                let mut mp = CACHEMAP.get().unwrap().write().await;
                *mp = new_map;
                drop(mp)
            }
            Err(e) => eprintln!("--后台同步失败: {:?}", e),
        }
    }
}
