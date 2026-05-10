use once_cell::sync::OnceCell;
use std::collections::HashMap;
use std::time::SystemTime;

use crate::logger::Logger;

// 如果用 parking_lot，要统一锁类型
use parking_lot::Mutex as ParkingMutex;

static STORE_PARKING: OnceCell<ParkingMutex<HashMap<String, (u32, SystemTime)>>> = OnceCell::new();

#[allow(dead_code)]
struct RouteRateLimiterParking {
    limit: u32,
    window_secs: u64,
}

#[allow(dead_code)]
impl RouteRateLimiterParking {
    pub fn new(limit: u32, window_secs: u64) -> Self {
        STORE_PARKING.get_or_init(|| ParkingMutex::new(HashMap::new()));
        Self { limit, window_secs }
    }
}

// 清理任务（对应 parking_lot 版本）
use tokio::time::{Duration, interval};

pub async fn cleanup_task() {
    let mut interval = interval(Duration::from_secs(300));
    let log = Logger::new().unwrap();
    // 每5分钟
    loop {
        interval.tick().await;
        if let Some(store) = STORE_PARKING.get() {
            let mut map = store.lock();
            let now = SystemTime::now();
            let before = map.len();
            map.retain(|_, (_, reset_time)| now <= *reset_time);
            let after = map.len();
            log.log_info(&format!(
                "清理了 {} 个过期限流条目，剩余: {}",
                before - after,
                after
            ));
        }
    }
}

// 在 main 里启动清理任务
// tokio::spawn(cleanup_task());
