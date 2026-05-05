use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum QuotaKind {
    FiveHourTokens,
    WeeklyTokens,
    MonthlyMcp,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum QuotaMetricId {
    FiveHourTokens,
    WeeklyTokens,
    MonthlyMcp,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaMetric {
    pub id: QuotaMetricId,
    pub label: &'static str,
    pub percentage: u8,
    pub next_reset_time: i64,
    pub usage: Option<i64>,
    pub current_value: Option<i64>,
    pub remaining: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaSnapshot {
    pub level: String,
    pub fetched_at: i64,
    pub metrics: Vec<QuotaMetric>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum QuotaParseError {
    #[error("quota response is not valid json: {0}")]
    Json(String),
    #[error("quota response failed: code {code}, msg {msg}")]
    ResponseFailed { code: i32, msg: String },
    #[error("quota response missing {0}")]
    Missing(&'static str),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiResponse {
    code: i32,
    msg: String,
    success: bool,
    data: Option<ApiData>,
}

#[derive(Debug, Deserialize)]
struct ApiData {
    level: String,
    limits: Vec<LimitItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LimitItem {
    #[serde(rename = "type")]
    limit_type: String,
    unit: i32,
    number: i32,
    percentage: u8,
    next_reset_time: i64,
    usage: Option<i64>,
    current_value: Option<i64>,
    remaining: Option<i64>,
}

pub fn parse_quota_response(body: &str, fetched_at: i64) -> Result<QuotaSnapshot, QuotaParseError> {
    let response: ApiResponse =
        serde_json::from_str(body).map_err(|error| QuotaParseError::Json(error.to_string()))?;

    if !response.success || response.code != 200 {
        return Err(QuotaParseError::ResponseFailed {
            code: response.code,
            msg: response.msg,
        });
    }

    let data = response.data.ok_or(QuotaParseError::Missing("data"))?;
    let mut by_kind: HashMap<QuotaKind, LimitItem> = HashMap::new();

    for item in data.limits {
        if let Some(kind) = classify_limit(&item) {
            by_kind.insert(kind, item);
        }
    }

    let mut metrics = Vec::with_capacity(3);
    metrics.push(metric_from_item(
        QuotaKind::FiveHourTokens,
        by_kind
            .remove(&QuotaKind::FiveHourTokens)
            .ok_or(QuotaParseError::Missing("five_hour_tokens"))?,
    ));
    metrics.push(metric_from_item(
        QuotaKind::WeeklyTokens,
        by_kind
            .remove(&QuotaKind::WeeklyTokens)
            .ok_or(QuotaParseError::Missing("weekly_tokens"))?,
    ));
    metrics.push(metric_from_item(
        QuotaKind::MonthlyMcp,
        by_kind
            .remove(&QuotaKind::MonthlyMcp)
            .ok_or(QuotaParseError::Missing("monthly_mcp"))?,
    ));

    Ok(QuotaSnapshot {
        level: data.level,
        fetched_at,
        metrics,
    })
}

fn classify_limit(item: &LimitItem) -> Option<QuotaKind> {
    match (item.limit_type.as_str(), item.unit, item.number) {
        ("TOKENS_LIMIT", 3, 5) => Some(QuotaKind::FiveHourTokens),
        ("TOKENS_LIMIT", 6, 1) => Some(QuotaKind::WeeklyTokens),
        ("TIME_LIMIT", 5, 1) => Some(QuotaKind::MonthlyMcp),
        _ => None,
    }
}

fn metric_from_item(kind: QuotaKind, item: LimitItem) -> QuotaMetric {
    match kind {
        QuotaKind::FiveHourTokens => QuotaMetric {
            id: QuotaMetricId::FiveHourTokens,
            label: "每5小时使用额度",
            percentage: item.percentage,
            next_reset_time: item.next_reset_time,
            usage: None,
            current_value: None,
            remaining: None,
        },
        QuotaKind::WeeklyTokens => QuotaMetric {
            id: QuotaMetricId::WeeklyTokens,
            label: "每周使用额度",
            percentage: item.percentage,
            next_reset_time: item.next_reset_time,
            usage: None,
            current_value: None,
            remaining: None,
        },
        QuotaKind::MonthlyMcp => QuotaMetric {
            id: QuotaMetricId::MonthlyMcp,
            label: "MCP 每月额度",
            percentage: item.percentage,
            next_reset_time: item.next_reset_time,
            usage: item.usage,
            current_value: item.current_value,
            remaining: item.remaining,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "code": 200,
      "msg": "操作成功",
      "data": {
        "limits": [
          {"type":"TOKENS_LIMIT","unit":3,"number":5,"percentage":1,"nextResetTime":1777967389490},
          {"type":"TOKENS_LIMIT","unit":6,"number":1,"percentage":1,"nextResetTime":1778551252993},
          {"type":"TIME_LIMIT","unit":5,"number":1,"usage":1000,"currentValue":0,"remaining":1000,"percentage":0,"nextResetTime":1780624852979}
        ],
        "level": "pro"
      },
      "success": true
    }"#;

    #[test]
    fn parses_confirmed_bigmodel_payload() {
        let snapshot = parse_quota_response(SAMPLE, 1777953167000).unwrap();

        assert_eq!(snapshot.level, "pro");
        assert_eq!(snapshot.fetched_at, 1777953167000);
        assert_eq!(snapshot.metrics.len(), 3);
        assert_eq!(snapshot.metrics[0].id, QuotaMetricId::FiveHourTokens);
        assert_eq!(snapshot.metrics[0].percentage, 1);
        assert_eq!(snapshot.metrics[0].next_reset_time, 1777967389490);
        assert_eq!(snapshot.metrics[1].id, QuotaMetricId::WeeklyTokens);
        assert_eq!(snapshot.metrics[2].id, QuotaMetricId::MonthlyMcp);
        assert_eq!(snapshot.metrics[2].usage, Some(1000));
        assert_eq!(snapshot.metrics[2].current_value, Some(0));
        assert_eq!(snapshot.metrics[2].remaining, Some(1000));
    }

    #[test]
    fn parses_payload_when_limits_are_reordered() {
        let body = r#"{
          "code": 200,
          "msg": "操作成功",
          "data": {
            "limits": [
              {"type":"TIME_LIMIT","unit":5,"number":1,"usage":1000,"currentValue":0,"remaining":1000,"percentage":0,"nextResetTime":1780624852979},
              {"type":"TOKENS_LIMIT","unit":6,"number":1,"percentage":1,"nextResetTime":1778551252993},
              {"type":"TOKENS_LIMIT","unit":3,"number":5,"percentage":1,"nextResetTime":1777967389490}
            ],
            "level": "pro"
          },
          "success": true
        }"#;

        let snapshot = parse_quota_response(body, 1).unwrap();

        assert_eq!(snapshot.metrics[0].id, QuotaMetricId::FiveHourTokens);
        assert_eq!(snapshot.metrics[1].id, QuotaMetricId::WeeklyTokens);
        assert_eq!(snapshot.metrics[2].id, QuotaMetricId::MonthlyMcp);
    }

    #[test]
    fn rejects_failed_api_response() {
        let error = parse_quota_response(
            r#"{"code":401,"msg":"未登录","data":null,"success":false}"#,
            1,
        )
        .unwrap_err();

        assert_eq!(
            error,
            QuotaParseError::ResponseFailed {
                code: 401,
                msg: "未登录".to_string()
            }
        );
    }

    #[test]
    fn rejects_payload_missing_required_metric() {
        let body = r#"{
          "code": 200,
          "msg": "操作成功",
          "data": {
            "limits": [
              {"type":"TOKENS_LIMIT","unit":3,"number":5,"percentage":1,"nextResetTime":1777967389490}
            ],
            "level": "pro"
          },
          "success": true
        }"#;

        let error = parse_quota_response(body, 1).unwrap_err();

        assert_eq!(error, QuotaParseError::Missing("weekly_tokens"));
    }
}
