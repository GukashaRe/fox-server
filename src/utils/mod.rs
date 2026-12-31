#![allow(clippy::collapsible_if)]

pub mod code;
pub mod fetch_ip;

use actix_web::dev::ServiceRequest;
use actix_web::{FromRequest, HttpMessage, HttpRequest};
use futures_util::future::{Ready, ready};

#[derive(Debug, Default)]
pub struct UserIP(pub String);

pub fn get_client_ip(req: &ServiceRequest) -> String {
    // 优先从代理头拿
    if let Some(s) = req.headers().get("X-Forwarded-For") {
        if let Ok(val) = s.to_str() {
            if let Some(ip) = val.split(',').next() {
                ip.trim().to_string();
            }
        }
    }

    // 兜底用 peer_addr
    req.peer_addr()
        .map(|addr| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

impl FromRequest for UserIP {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
        let ip = req
            .extensions()
            .get::<UserIP>()
            .map(|v| v.0.clone())
            .unwrap_or_else(|| "unknown".into());
        ready(Ok(UserIP(ip)))
    }
}
