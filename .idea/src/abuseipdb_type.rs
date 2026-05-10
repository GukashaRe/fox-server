use serde::{Deserialize, Serialize};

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
