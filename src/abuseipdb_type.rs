use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AbuseReport {
    pub reported_at: String,
    pub comment: String,
    pub categories: Vec<u32>,
    pub reporter_id: u32,
    pub reporter_country_code: String,
    pub reporter_country_name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IpData {
    pub ip_address: String,
    pub is_public: bool,
    pub ip_version: u8,
    pub is_whitelisted: bool,
    pub abuse_confidence_score: u32,
    pub country_code: String,
    pub usage_type: String,
    pub isp: String,
    pub domain: String,
    pub hostnames: Vec<String>,
    pub is_tor: bool,
    pub total_reports: u32,
    pub num_distinct_users: u32,
    pub last_reported_at: Option<String>,
    pub reports: Option<Vec<AbuseReport>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AbuseIpDBReportRoot {
    pub data: IpData,
}
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct DomainInfo {
    pub name: String,
    pub status: String,
    pub bulk: bool,
    #[serde(rename = "preloadedDomain")]
    pub preloaded_domain: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct ApiResponse {
    pub errors: Vec<ErrorDetail>,
    pub warnings: Vec<Value>, // 如果warnings有具体结构
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: String,
    pub summary: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct _WarningDetail {
    // 根据实际warning结构定义字段
    // 例如：
    // pub code: String,
    // pub message: String,
}
