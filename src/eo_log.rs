use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use std::net::IpAddr;
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CdnLogEntryEnhanced {
    #[serde(rename = "ClientState")]
    pub client_state: String,

    #[serde(rename = "EdgeSeverRegion")]
    pub edge_server_region: String,

    #[serde(rename = "ClientDeviceType")]
    pub client_device_type: ClientDeviceType,

    #[serde(rename = "RequestID")]
    pub request_id: String,

    #[serde(rename = "EdgeException")]
    pub edge_exception: EdgeException,

    #[serde(rename = "RequestHost")]
    pub request_host: String,

    #[serde(rename = "RequestMethod")]
    pub request_method: HttpMethod,

    #[serde(rename = "RequestUrlQueryString")]
    pub request_url_query_string: Option<String>,

    #[serde(rename = "LogTime")]
    pub log_time: DateTime<Utc>,

    #[serde(rename = "RequestUrl")]
    pub request_url: String,

    #[serde(rename = "ClientPort")]
    pub client_port: u16,

    #[serde(rename = "EdgeResponseBodyBytes")]
    pub edge_response_body_bytes: u64,

    #[serde(rename = "RequestProtocol")]
    pub request_protocol: String,

    #[serde(rename = "EdgeServerID")]
    pub edge_server_id: String,

    #[serde(rename = "EdgeCacheStatus")]
    pub edge_cache_status: CacheStatus,

    #[serde(rename = "EdgeFunctionSubrequest")]
    pub edge_function_subrequest: u8,

    #[serde(rename = "EdgeResponseBytes")]
    pub edge_response_bytes: u64,

    #[serde(rename = "RequestBodyBytes")]
    pub request_body_bytes: u64,

    #[serde(rename = "ClientConnectionID")]
    pub client_connection_id: String,

    #[serde(rename = "ContentID")]
    pub content_id: String,

    #[serde(rename = "EdgeInternalTime")]
    pub edge_internal_time: u32,

    #[serde(rename = "RequestBytes")]
    pub request_bytes: u64,

    #[serde(rename = "EdgeResponseTime")]
    pub edge_response_time: u32,

    #[serde(rename = "ParentRequestID")]
    pub parent_request_id: Option<String>,

    #[serde(rename = "ClientRegion")]
    pub client_region: String,

    #[serde(rename = "EdgeServerRegionTopDivision")]
    pub edge_server_region_top_division: String,

    #[serde(rename = "RequestSSLProtocol")]
    pub request_ssl_protocol: SslProtocol,

    #[serde(rename = "RequestScheme")]
    pub request_scheme: HttpScheme,

    #[serde(rename = "RemotePort")]
    pub remote_port: u16,

    #[serde(rename = "ClientISP")]
    pub client_isp: String,

    #[serde(rename = "RequestTime")]
    pub request_time: DateTime<Utc>,

    #[serde(rename = "EdgeResponseStatusCode")]
    pub edge_response_status_code: u16,

    #[serde(rename = "ClientIP")]
    pub client_ip: IpAddr,

    #[serde(rename = "RequestReferer")]
    pub request_referer: Option<String>,

    #[serde(rename = "EdgeEndTime")]
    pub edge_end_time: DateTime<Utc>,

    #[serde(rename = "RequestUA")]
    pub request_ua: String,

    #[serde(rename = "EdgeServerIP")]
    pub edge_server_ip: IpAddr,

    #[serde(rename = "RequestRange")]
    pub request_range: Option<HttpRange>,

    #[serde(rename = "RequestStatus")]
    pub request_status: RequestStatus,
}

// ========== 枚举类型定义 ==========

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub enum ClientDeviceType {
    Pc,
    Mobile,
    Tablet,
    Tv,
    Bot,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EdgeException {
    NoException,
    Timeout,
    ConnectionError,
    DnsError,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Head,
    Options,
    Patch,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum CacheStatus {
    Hit,
    Miss,
    Dynamic,
    Pass,
    Bypass,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum SslProtocol {
    Tls13,
    Tls12,
    Tls11,
    Tls10,
    Sslv3,
    None,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpScheme {
    Http,
    Https,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RequestStatus {
    #[serde(rename = "1")]
    Success,
    #[serde(rename = "0")]
    Failed,
    #[serde(other)]
    Other,
}

// ========== HttpRange ==========
// 注意：不要加 #[derive(Deserialize)]，因为下面手动实现了
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HttpRange {
    pub start: u64,
    pub end: u64,
    pub total: Option<u64>,
}

impl FromStr for HttpRange {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "-" {
            return Err("empty range".to_string());
        }

        let parts: Vec<&str> = s.trim_start_matches("bytes=").split('/').collect();
        let range_parts: Vec<&str> = parts[0].split('-').collect();

        let start = range_parts[0].parse().map_err(|_| "invalid start")?;
        let end = range_parts[1].parse().map_err(|_| "invalid end")?;
        let total = if parts.len() > 1 {
            if parts[1] == "*" {
                None
            } else {
                Some(parts[1].parse().map_err(|_| "invalid total")?)
            }
        } else {
            None
        };

        Ok(HttpRange { start, end, total })
    }
}

// 手动实现 Deserialize
impl<'de> Deserialize<'de> for HttpRange {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        HttpRange::from_str(&s).map_err(serde::de::Error::custom)
    }
}

// ========== 测试 ==========

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize() {
        let json = r#"
        {
            "ClientState": "CH-AH",
            "EdgeSeverRegion": "SG",
            "ClientDeviceType": "PC",
            "RequestID": "13515444256055847385",
            "EdgeException": "no_exception",
            "RequestHost": "www.tencent.com",
            "RequestMethod": "GET",
            "RequestUrlQueryString": "-",
            "LogTime": "2022-07-01T02:37:13Z",
            "RequestUrl": "/en-us/about.html",
            "ClientPort": 61369,
            "EdgeResponseBodyBytes": 39107,
            "RequestProtocol": "HTTP/2.0",
            "EdgeServerID": "336d5ebc5436534e61d16e63ddfca327",
            "EdgeCacheStatus": "hit",
            "EdgeFunctionSubrequest": 0,
            "EdgeResponseBytes": 39430,
            "RequestBodyBytes": 0,
            "ClientConnectionID": "5102358344560972847",
            "ContentID": "zone-223f8tfexjue",
            "EdgeInternalTime": 334,
            "RequestBytes": 237,
            "EdgeResponseTime": 366,
            "ParentRequestID": "-",
            "ClientRegion": "CN",
            "EdgeServerRegionTopDivision": "",
            "RequestSSLProtocol": "TLS1.3",
            "RequestScheme": "HTTPS",
            "RemotePort": 443,
            "ClientISP": "中国移动",
            "RequestTime": "2022-07-01T02:37:13Z",
            "EdgeResponseStatusCode": 200,
            "ClientIP": "182.253.34.184",
            "RequestReferer": "https://www.google.com/",
            "EdgeEndTime": "2022-07-01T02:37:13Z",
            "RequestUA": "Mozilla/5.0",
            "EdgeServerIP": "43.132.80.49",
            "RequestRange": "0-100/200",
            "RequestStatus": "1"
        }"#;

        let entry: CdnLogEntryEnhanced = serde_json::from_str(json).unwrap();

        assert_eq!(entry.client_state, "CH-AH");
        assert_eq!(entry.edge_exception, EdgeException::NoException);
        assert_eq!(entry.request_method, HttpMethod::Get);
        assert_eq!(entry.edge_response_status_code, 200);
        assert_eq!(entry.request_status, RequestStatus::Success);

        // 验证 RequestRange 解析
        if let Some(range) = entry.request_range {
            assert_eq!(range.start, 0);
            assert_eq!(range.end, 100);
            assert_eq!(range.total, Some(200));
        } else {
            panic!("request_range should not be None");
        }
    }
}
