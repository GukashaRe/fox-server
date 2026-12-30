use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct RespondRoot<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
    pub user_ip: String,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct QQRespond {
    pub record_id: String,
    pub is_group_blacklist: bool,
    pub record_time: DateTime<Utc>,
}
#[allow(unused)]
impl<T> RespondRoot<T> {
    pub fn new(code: i32, message: impl Into<String>, data: Option<T>, ip: String) -> Self {
        Self {
            code,
            message: message.into(),
            data,
            user_ip: ip,
        }
    }
}
