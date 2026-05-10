// logger.rs
use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Arc, Mutex};

// 使用 Arc<Mutex<File>> 使其线程安全
#[derive(Clone)]
pub struct Logger {
    file: Arc<Mutex<std::fs::File>>,
}

#[allow(dead_code)]
impl Logger {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("/var/log/foxapi.log")?;

        Ok(Logger {
            file: Arc::new(Mutex::new(file)),
        })
    }

    pub fn log_info(&self, msg: &str) {
        let now = Local::now().format("%d/%m/%Y %H:%M").to_string();
        if let Ok(mut file) = self.file.lock() {
            let _ = writeln!(*file, "{now} [info] {msg}");
        }
    }

    pub fn log_error(&self, msg: &str) {
        let now = Local::now().format("%d/%m/%Y %H:%M").to_string();
        if let Ok(mut file) = self.file.lock() {
            let _ = writeln!(*file, "{now} [error] {msg}");
        }
    }
}
