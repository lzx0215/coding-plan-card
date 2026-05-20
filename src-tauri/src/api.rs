use crate::credentials::CredentialsInput;
use crate::quota::{parse_quota_response, QuotaSnapshot};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_LANGUAGE, AUTHORIZATION, CONTENT_TYPE};
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;

pub const DEFAULT_ENDPOINT: &str = "https://open.bigmodel.cn/api/monitor/usage/quota/limit";

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum QuotaClientError {
    #[error("credential values are incomplete")]
    MissingCredentials,
    #[error("authentication expired")]
    AuthenticationExpired,
    #[error("quota endpoint returned status {0}")]
    HttpStatus(u16),
    #[error("network request failed: {0}")]
    Network(String),
    #[error("quota response parse failed: {0}")]
    Parse(String),
}

#[derive(Clone)]
pub struct QuotaClient {
    endpoint: Url,
    client: reqwest::Client,
}

impl QuotaClient {
    pub fn new(endpoint: Url) -> Self {
        Self {
            endpoint,
            client: reqwest::Client::new(),
        }
    }

    pub fn default() -> Self {
        Self::new(Url::parse(DEFAULT_ENDPOINT).expect("default BigModel endpoint is valid"))
    }

    pub async fn fetch_quota(
        &self,
        credentials: &CredentialsInput,
    ) -> Result<QuotaSnapshot, QuotaClientError> {
        let headers = build_headers(credentials)?;
        let response = self
            .client
            .get(self.endpoint.clone())
            .headers(headers)
            .send()
            .await
            .map_err(|e| QuotaClientError::Network(e.to_string()))?;

        let status = response.status();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(QuotaClientError::AuthenticationExpired);
        }
        if !status.is_success() {
            return Err(QuotaClientError::HttpStatus(status.as_u16()));
        }

        let body = response
            .text()
            .await
            .map_err(|e| QuotaClientError::Network(e.to_string()))?;

        parse_quota_response(&body, current_epoch_millis())
            .map_err(|e| QuotaClientError::Parse(e.to_string()))
    }
}

fn build_headers(credentials: &CredentialsInput) -> Result<HeaderMap, QuotaClientError> {
    if credentials.api_key.trim().is_empty() {
        return Err(QuotaClientError::MissingCredentials);
    }

    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(credentials.api_key.trim())
            .map_err(|e| QuotaClientError::Network(e.to_string()))?,
    );
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("zh-CN,zh"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    Ok(headers)
}

fn current_epoch_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is after Unix epoch")
        .as_millis() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::Method::GET;
    use httpmock::MockServer;

    fn credentials() -> CredentialsInput {
        CredentialsInput {
            api_key: "sk-test".to_string(),
        }
    }

    fn success_body() -> &'static str {
        r#"{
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
        }"#
    }

    #[tokio::test]
    async fn sends_required_auth_headers_and_parses_snapshot() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/monitor/usage/quota/limit")
                .header("authorization", "sk-test")
                .header("accept-language", "zh-CN,zh")
                .header("content-type", "application/json");
            then.status(200)
                .header("content-type", "application/json")
                .body(success_body());
        });

        let client = QuotaClient::new(
            Url::parse(&format!("{}/api/monitor/usage/quota/limit", server.base_url())).unwrap(),
        );

        let snapshot = client.fetch_quota(&credentials()).await.unwrap();

        mock.assert();
        assert_eq!(snapshot.level, "pro");
        assert_eq!(snapshot.metrics.len(), 3);
    }

    #[tokio::test]
    async fn maps_unauthorized_status_to_authentication_expired() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/monitor/usage/quota/limit");
            then.status(401).body("unauthorized");
        });

        let client = QuotaClient::new(
            Url::parse(&format!("{}/api/monitor/usage/quota/limit", server.base_url())).unwrap(),
        );

        let error = client.fetch_quota(&credentials()).await.unwrap_err();

        assert_eq!(error, QuotaClientError::AuthenticationExpired);
    }
}
