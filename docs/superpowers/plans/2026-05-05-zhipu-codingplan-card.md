# Zhipu Coding Plan Desktop Card Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Windows desktop floating card that displays Zhipu Coding Plan quota usage from the BigModel quota endpoint.

**Architecture:** A Tauri 2 desktop app owns the native window and secure local credential access. The Rust backend stores `cookie`, `authorization`, and `user-agent`, fetches `GET https://open.bigmodel.cn/api/monitor/usage/quota/limit`, normalizes the response into stable quota metrics, and exposes commands to the TypeScript frontend. The frontend renders a small always-on-top card with refresh, settings, error, loading, and threshold states.

**Tech Stack:** Tauri 2, Rust, `reqwest`, `keyring`, `serde`, vanilla TypeScript, Vite, Vitest, Windows Credential Manager.

---

## Confirmed API Contract

Endpoint:

```text
GET https://open.bigmodel.cn/api/monitor/usage/quota/limit
```

Required request headers:

```text
cookie: copied from the logged-in BigModel browser request
authorization: copied from the logged-in BigModel browser request
user-agent: copied from the browser request
```

Quota metric mapping must use stable field identification instead of array position:

```text
TOKENS_LIMIT + unit=3 + number=5 -> five_hour_tokens
TOKENS_LIMIT + unit=6 + number=1 -> weekly_tokens
TIME_LIMIT   + unit=5 + number=1 -> monthly_mcp
```

The API returns millisecond timestamps. Display them in the user's local timezone.

## References

- Tauri official project creation guide: https://v2.tauri.app/start/create-project/
- Rust `keyring` crate entry API: https://docs.rs/keyring/latest/keyring/struct.Entry.html
- Rust `keyring` Windows backend note: https://docs.rs/keyring/latest/x86_64-pc-windows-msvc/keyring/windows/index.html

## File Structure

Create or modify these files inside `D:\AiProgram\zhipu-codingplan-card` after scaffolding the Tauri project:

```text
package.json
index.html
src/main.ts
src/style.css
src/types.ts
src/api.ts
src/format.ts
src/format.test.ts
src-tauri/Cargo.toml
src-tauri/tauri.conf.json
src-tauri/src/main.rs
src-tauri/src/lib.rs
src-tauri/src/quota.rs
src-tauri/src/credentials.rs
src-tauri/src/api.rs
src-tauri/src/commands.rs
docs/superpowers/plans/2026-05-05-zhipu-codingplan-card.md
```

Responsibility boundaries:

```text
src-tauri/src/quota.rs       Parse and normalize the BigModel quota JSON.
src-tauri/src/credentials.rs Store and retrieve local secrets through Windows Credential Manager.
src-tauri/src/api.rs         Fetch quota data with required authentication headers.
src-tauri/src/commands.rs    Expose Tauri commands to the frontend.
src-tauri/src/lib.rs         Wire Tauri state and commands.
src/types.ts                 Shared frontend DTOs.
src/api.ts                   Tauri command wrapper functions.
src/format.ts                Local time formatting and display helpers.
src/main.ts                  Card UI state and interactions.
src/style.css                Desktop card layout, thresholds, and settings view.
```

## Task 1: Scaffold The Tauri Project

**Files:**
- Create: `package.json`
- Create: `index.html`
- Create: `src/main.ts`
- Create: `src/style.css`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`

- [ ] **Step 1: Initialize git in the project directory**

Run in PowerShell:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
if (!(Test-Path .git)) { git init }
```

Expected: a `.git` directory exists in `D:\AiProgram\zhipu-codingplan-card`.

- [ ] **Step 2: Scaffold Tauri 2 with vanilla TypeScript**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm create tauri-app@latest . -- --template vanilla-ts --manager npm
```

Expected: `src-tauri`, `src`, `package.json`, and `index.html` are created. If the CLI asks for choices, select:

```text
Project name: zhipu-codingplan-card
Identifier: com.local.zhipu-codingplan-card
Frontend language: TypeScript / JavaScript
Package manager: npm
UI template: Vanilla
UI flavor: TypeScript
```

- [ ] **Step 3: Install frontend test dependencies**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm install -D vitest jsdom @testing-library/dom @testing-library/user-event
```

Expected: `package.json` contains `vitest`, `jsdom`, `@testing-library/dom`, and `@testing-library/user-event` under `devDependencies`.

- [ ] **Step 4: Install Rust dependencies**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card\src-tauri
cargo add serde --features derive
cargo add serde_json
cargo add reqwest --features json,rustls-tls
cargo add thiserror
cargo add keyring@3
cargo add chrono --features serde
cargo add url
cargo add tokio --features macros,rt-multi-thread
cargo add --dev httpmock
```

Expected: `src-tauri/Cargo.toml` contains these dependency groups.

- [ ] **Step 5: Add frontend test scripts**

Modify `package.json` so `scripts` contains these entries while preserving the scaffolded Tauri scripts:

```json
{
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "test": "vitest run",
    "test:watch": "vitest"
  }
}
```

- [ ] **Step 6: Verify scaffold**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm run build
cd src-tauri
cargo test
```

Expected: frontend build succeeds and Rust tests compile.

- [ ] **Step 7: Commit scaffold**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add .
git commit -m "chore: scaffold zhipu coding plan card"
```

Expected: one commit records the empty working app.

## Task 2: Add Backend Quota Parser

**Files:**
- Create: `src-tauri/src/quota.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create the parser test and implementation together**

Create `src-tauri/src/quota.rs` with this content:

```rust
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
```

- [ ] **Step 2: Export the parser module**

Modify `src-tauri/src/lib.rs` so it declares the module near the top:

```rust
pub mod quota;
```

If the scaffold generated a `run()` function, keep it in the same file.

- [ ] **Step 3: Run parser tests**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card\src-tauri
cargo test quota
```

Expected: all four quota parser tests pass.

- [ ] **Step 4: Commit parser**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add src-tauri/src/quota.rs src-tauri/src/lib.rs src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "feat: parse zhipu quota response"
```

Expected: one commit contains only parser-related changes.

## Task 3: Add Secure Credential Storage

**Files:**
- Create: `src-tauri/src/credentials.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create credential storage implementation and tests**

Create `src-tauri/src/credentials.rs`:

```rust
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

const SERVICE_NAME: &str = "zhipu-codingplan-card";
const COOKIE_KEY: &str = "bigmodel-cookie";
const AUTHORIZATION_KEY: &str = "bigmodel-authorization";
const USER_AGENT_KEY: &str = "bigmodel-user-agent";

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsInput {
    pub cookie: String,
    pub authorization: String,
    pub user_agent: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialStatus {
    pub has_cookie: bool,
    pub has_authorization: bool,
    pub has_user_agent: bool,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CredentialError {
    #[error("cookie is empty")]
    EmptyCookie,
    #[error("authorization is empty")]
    EmptyAuthorization,
    #[error("user-agent is empty")]
    EmptyUserAgent,
    #[error("credential store failed: {0}")]
    Store(String),
}

pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<(), CredentialError>;
    fn get(&self, key: &str) -> Result<Option<String>, CredentialError>;
    fn delete(&self, key: &str) -> Result<(), CredentialError>;
}

pub struct KeyringSecretStore;

impl SecretStore for KeyringSecretStore {
    fn set(&self, key: &str, value: &str) -> Result<(), CredentialError> {
        let entry = Entry::new(SERVICE_NAME, key).map_err(|error| CredentialError::Store(error.to_string()))?;
        entry
            .set_password(value)
            .map_err(|error| CredentialError::Store(error.to_string()))
    }

    fn get(&self, key: &str) -> Result<Option<String>, CredentialError> {
        let entry = Entry::new(SERVICE_NAME, key).map_err(|error| CredentialError::Store(error.to_string()))?;
        match entry.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(CredentialError::Store(error.to_string())),
        }
    }

    fn delete(&self, key: &str) -> Result<(), CredentialError> {
        let entry = Entry::new(SERVICE_NAME, key).map_err(|error| CredentialError::Store(error.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(CredentialError::Store(error.to_string())),
        }
    }
}

pub fn save_credentials(
    store: &dyn SecretStore,
    input: CredentialsInput,
) -> Result<CredentialStatus, CredentialError> {
    let cookie = input.cookie.trim();
    let authorization = input.authorization.trim();
    let user_agent = input.user_agent.trim();

    if cookie.is_empty() {
        return Err(CredentialError::EmptyCookie);
    }
    if authorization.is_empty() {
        return Err(CredentialError::EmptyAuthorization);
    }
    if user_agent.is_empty() {
        return Err(CredentialError::EmptyUserAgent);
    }

    store.set(COOKIE_KEY, cookie)?;
    store.set(AUTHORIZATION_KEY, authorization)?;
    store.set(USER_AGENT_KEY, user_agent)?;

    credential_status(store)
}

pub fn load_credentials(store: &dyn SecretStore) -> Result<Option<CredentialsInput>, CredentialError> {
    let cookie = store.get(COOKIE_KEY)?;
    let authorization = store.get(AUTHORIZATION_KEY)?;
    let user_agent = store.get(USER_AGENT_KEY)?;

    match (cookie, authorization, user_agent) {
        (Some(cookie), Some(authorization), Some(user_agent)) => Ok(Some(CredentialsInput {
            cookie,
            authorization,
            user_agent,
        })),
        _ => Ok(None),
    }
}

pub fn credential_status(store: &dyn SecretStore) -> Result<CredentialStatus, CredentialError> {
    Ok(CredentialStatus {
        has_cookie: store.get(COOKIE_KEY)?.is_some(),
        has_authorization: store.get(AUTHORIZATION_KEY)?.is_some(),
        has_user_agent: store.get(USER_AGENT_KEY)?.is_some(),
    })
}

pub fn clear_credentials(store: &dyn SecretStore) -> Result<CredentialStatus, CredentialError> {
    store.delete(COOKIE_KEY)?;
    store.delete(AUTHORIZATION_KEY)?;
    store.delete(USER_AGENT_KEY)?;
    credential_status(store)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MemorySecretStore {
        values: Mutex<HashMap<String, String>>,
    }

    impl SecretStore for MemorySecretStore {
        fn set(&self, key: &str, value: &str) -> Result<(), CredentialError> {
            self.values.lock().unwrap().insert(key.to_string(), value.to_string());
            Ok(())
        }

        fn get(&self, key: &str) -> Result<Option<String>, CredentialError> {
            Ok(self.values.lock().unwrap().get(key).cloned())
        }

        fn delete(&self, key: &str) -> Result<(), CredentialError> {
            self.values.lock().unwrap().remove(key);
            Ok(())
        }
    }

    #[test]
    fn saves_and_loads_credentials() {
        let store = MemorySecretStore::default();

        let status = save_credentials(
            &store,
            CredentialsInput {
                cookie: " session=abc ".to_string(),
                authorization: " Bearer token ".to_string(),
                user_agent: " Mozilla/5.0 ".to_string(),
            },
        )
        .unwrap();

        assert_eq!(
            status,
            CredentialStatus {
                has_cookie: true,
                has_authorization: true,
                has_user_agent: true
            }
        );

        let loaded = load_credentials(&store).unwrap().unwrap();
        assert_eq!(loaded.cookie, "session=abc");
        assert_eq!(loaded.authorization, "Bearer token");
        assert_eq!(loaded.user_agent, "Mozilla/5.0");
    }

    #[test]
    fn rejects_empty_cookie() {
        let store = MemorySecretStore::default();

        let error = save_credentials(
            &store,
            CredentialsInput {
                cookie: " ".to_string(),
                authorization: "Bearer token".to_string(),
                user_agent: "Mozilla/5.0".to_string(),
            },
        )
        .unwrap_err();

        assert_eq!(error, CredentialError::EmptyCookie);
    }

    #[test]
    fn clears_credentials() {
        let store = MemorySecretStore::default();

        save_credentials(
            &store,
            CredentialsInput {
                cookie: "session=abc".to_string(),
                authorization: "Bearer token".to_string(),
                user_agent: "Mozilla/5.0".to_string(),
            },
        )
        .unwrap();

        let status = clear_credentials(&store).unwrap();

        assert_eq!(
            status,
            CredentialStatus {
                has_cookie: false,
                has_authorization: false,
                has_user_agent: false
            }
        );
    }
}
```

- [ ] **Step 2: Export credential module**

Modify `src-tauri/src/lib.rs`:

```rust
pub mod credentials;
pub mod quota;
```

- [ ] **Step 3: Run credential tests**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card\src-tauri
cargo test credentials
```

Expected: credential unit tests pass without writing real Windows credentials.

- [ ] **Step 4: Commit credential storage**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add src-tauri/src/credentials.rs src-tauri/src/lib.rs src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "feat: store bigmodel credentials securely"
```

Expected: one commit contains secure storage code and tests.

## Task 4: Add Quota HTTP Client

**Files:**
- Create: `src-tauri/src/api.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create HTTP client implementation and tests**

Create `src-tauri/src/api.rs`:

```rust
use crate::credentials::CredentialsInput;
use crate::quota::{parse_quota_response, QuotaSnapshot};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, COOKIE, USER_AGENT};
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
            .map_err(|error| QuotaClientError::Network(error.to_string()))?;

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
            .map_err(|error| QuotaClientError::Network(error.to_string()))?;

        parse_quota_response(&body, current_epoch_millis())
            .map_err(|error| QuotaClientError::Parse(error.to_string()))
    }
}

fn build_headers(credentials: &CredentialsInput) -> Result<HeaderMap, QuotaClientError> {
    if credentials.cookie.trim().is_empty()
        || credentials.authorization.trim().is_empty()
        || credentials.user_agent.trim().is_empty()
    {
        return Err(QuotaClientError::MissingCredentials);
    }

    let mut headers = HeaderMap::new();
    headers.insert(
        COOKIE,
        HeaderValue::from_str(credentials.cookie.trim())
            .map_err(|error| QuotaClientError::Network(error.to_string()))?,
    );
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(credentials.authorization.trim())
            .map_err(|error| QuotaClientError::Network(error.to_string()))?,
    );
    headers.insert(
        USER_AGENT,
        HeaderValue::from_str(credentials.user_agent.trim())
            .map_err(|error| QuotaClientError::Network(error.to_string()))?,
    );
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
            cookie: "session=abc".to_string(),
            authorization: "Bearer token".to_string(),
            user_agent: "Mozilla/5.0".to_string(),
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
                .header("cookie", "session=abc")
                .header("authorization", "Bearer token")
                .header("user-agent", "Mozilla/5.0");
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
```

- [ ] **Step 2: Export API module**

Modify `src-tauri/src/lib.rs`:

```rust
pub mod api;
pub mod credentials;
pub mod quota;
```

- [ ] **Step 3: Run HTTP client tests**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card\src-tauri
cargo test api
```

Expected: mock server tests pass and no real BigModel request is sent.

- [ ] **Step 4: Commit HTTP client**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add src-tauri/src/api.rs src-tauri/src/lib.rs src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "feat: fetch zhipu quota endpoint"
```

Expected: one commit contains the quota client and tests.

## Task 5: Add Tauri Commands And Native Window Config

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/tauri.conf.json`

- [ ] **Step 1: Create command module**

Create `src-tauri/src/commands.rs`:

```rust
use crate::api::{QuotaClient, QuotaClientError};
use crate::credentials::{
    clear_credentials, credential_status, load_credentials, save_credentials, CredentialStatus,
    CredentialsInput, KeyringSecretStore,
};
use crate::quota::QuotaSnapshot;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub secret_store: Arc<KeyringSecretStore>,
    pub quota_client: QuotaClient,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            secret_store: Arc::new(KeyringSecretStore),
            quota_client: QuotaClient::default(),
        }
    }
}

#[tauri::command]
pub fn save_bigmodel_credentials(
    state: State<'_, AppState>,
    input: CredentialsInput,
) -> Result<CredentialStatus, String> {
    save_credentials(state.secret_store.as_ref(), input).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_credential_status(state: State<'_, AppState>) -> Result<CredentialStatus, String> {
    credential_status(state.secret_store.as_ref()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn clear_bigmodel_credentials(state: State<'_, AppState>) -> Result<CredentialStatus, String> {
    clear_credentials(state.secret_store.as_ref()).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn fetch_quota_snapshot(state: State<'_, AppState>) -> Result<QuotaSnapshot, String> {
    let credentials = load_credentials(state.secret_store.as_ref())
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "credentials are not configured".to_string())?;

    state
        .quota_client
        .fetch_quota(&credentials)
        .await
        .map_err(command_error_message)
}

fn command_error_message(error: QuotaClientError) -> String {
    match error {
        QuotaClientError::AuthenticationExpired => "认证已失效，请更新 Cookie 和 Authorization".to_string(),
        other => other.to_string(),
    }
}
```

- [ ] **Step 2: Wire modules and commands**

Modify `src-tauri/src/lib.rs` to contain:

```rust
pub mod api;
pub mod commands;
pub mod credentials;
pub mod quota;

use commands::{
    clear_bigmodel_credentials, fetch_quota_snapshot, get_credential_status,
    save_bigmodel_credentials, AppState,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            save_bigmodel_credentials,
            get_credential_status,
            clear_bigmodel_credentials,
            fetch_quota_snapshot
        ])
        .run(tauri::generate_context!())
        .expect("error while running zhipu coding plan card");
}
```

- [ ] **Step 3: Keep native entry point minimal**

Modify `src-tauri/src/main.rs` to contain:

```rust
fn main() {
    zhipu_codingplan_card_lib::run();
}
```

If the scaffold uses a different generated library crate name, use the exact generated crate name from `src-tauri/Cargo.toml` and preserve the `::run()` call.

- [ ] **Step 4: Configure desktop-card window**

Modify `src-tauri/tauri.conf.json` so the main window config contains:

```json
{
  "productName": "Zhipu Coding Plan Card",
  "version": "0.1.0",
  "identifier": "com.local.zhipu-codingplan-card",
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "Coding Plan",
        "width": 380,
        "height": 500,
        "minWidth": 340,
        "minHeight": 420,
        "decorations": false,
        "transparent": true,
        "alwaysOnTop": true,
        "resizable": true,
        "skipTaskbar": false
      }
    ],
    "security": {
      "csp": null
    }
  }
}
```

Keep scaffolded `build` and `bundle` sections in the same file.

- [ ] **Step 5: Check command compilation**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card\src-tauri
cargo test
```

Expected: all Rust tests pass and command code compiles.

- [ ] **Step 6: Commit commands**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add src-tauri/src/commands.rs src-tauri/src/lib.rs src-tauri/src/main.rs src-tauri/tauri.conf.json
git commit -m "feat: expose quota commands to desktop UI"
```

Expected: one commit wires backend commands and desktop window settings.

## Task 6: Add Frontend Types, API Wrappers, And Formatters

**Files:**
- Create: `src/types.ts`
- Create: `src/api.ts`
- Create: `src/format.ts`
- Create: `src/format.test.ts`

- [ ] **Step 1: Create shared frontend types**

Create `src/types.ts`:

```ts
export type QuotaMetricId = 'five_hour_tokens' | 'weekly_tokens' | 'monthly_mcp';

export interface QuotaMetric {
  id: QuotaMetricId;
  label: string;
  percentage: number;
  nextResetTime: number;
  usage?: number | null;
  currentValue?: number | null;
  remaining?: number | null;
}

export interface QuotaSnapshot {
  level: string;
  fetchedAt: number;
  metrics: QuotaMetric[];
}

export interface CredentialsInput {
  cookie: string;
  authorization: string;
  userAgent: string;
}

export interface CredentialStatus {
  hasCookie: boolean;
  hasAuthorization: boolean;
  hasUserAgent: boolean;
}

export type LoadState = 'idle' | 'loading' | 'ready' | 'needs_credentials' | 'error';
```

- [ ] **Step 2: Create Tauri command wrappers**

Create `src/api.ts`:

```ts
import { invoke } from '@tauri-apps/api/core';
import type { CredentialStatus, CredentialsInput, QuotaSnapshot } from './types';

export function getCredentialStatus(): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('get_credential_status');
}

export function saveBigModelCredentials(input: CredentialsInput): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('save_bigmodel_credentials', { input });
}

export function clearBigModelCredentials(): Promise<CredentialStatus> {
  return invoke<CredentialStatus>('clear_bigmodel_credentials');
}

export function fetchQuotaSnapshot(): Promise<QuotaSnapshot> {
  return invoke<QuotaSnapshot>('fetch_quota_snapshot');
}
```

- [ ] **Step 3: Create display formatters**

Create `src/format.ts`:

```ts
import type { QuotaMetric } from './types';

const DATE_TIME_FORMAT = new Intl.DateTimeFormat('zh-CN', {
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
});

const TIME_FORMAT = new Intl.DateTimeFormat('zh-CN', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
});

export function formatResetTime(metric: QuotaMetric, now = new Date()): string {
  const reset = new Date(metric.nextResetTime);
  if (metric.id === 'five_hour_tokens' && isSameLocalDate(reset, now)) {
    return TIME_FORMAT.format(reset);
  }
  return DATE_TIME_FORMAT.format(reset).replaceAll('/', '-');
}

export function formatFetchedAt(timestamp: number): string {
  return TIME_FORMAT.format(new Date(timestamp));
}

export function usageTone(percentage: number): 'normal' | 'warning' | 'danger' {
  if (percentage >= 90) return 'danger';
  if (percentage >= 75) return 'warning';
  return 'normal';
}

export function metricSubtitle(metric: QuotaMetric): string {
  if (metric.id === 'monthly_mcp' && metric.remaining != null && metric.usage != null) {
    return `剩余 ${metric.remaining} / 总量 ${metric.usage}`;
  }
  return '已使用';
}

function isSameLocalDate(left: Date, right: Date): boolean {
  return (
    left.getFullYear() === right.getFullYear() &&
    left.getMonth() === right.getMonth() &&
    left.getDate() === right.getDate()
  );
}
```

- [ ] **Step 4: Create formatter tests**

Create `src/format.test.ts`:

```ts
import { describe, expect, it } from 'vitest';
import { formatFetchedAt, formatResetTime, metricSubtitle, usageTone } from './format';
import type { QuotaMetric } from './types';

const fiveHour: QuotaMetric = {
  id: 'five_hour_tokens',
  label: '每5小时使用额度',
  percentage: 1,
  nextResetTime: new Date('2026-05-05T15:49:49+08:00').getTime(),
};

const monthly: QuotaMetric = {
  id: 'monthly_mcp',
  label: 'MCP 每月额度',
  percentage: 0,
  usage: 1000,
  currentValue: 0,
  remaining: 1000,
  nextResetTime: new Date('2026-06-05T10:00:52+08:00').getTime(),
};

describe('formatResetTime', () => {
  it('shows same-day five-hour reset as time only', () => {
    expect(formatResetTime(fiveHour, new Date('2026-05-05T11:05:00+08:00'))).toBe('15:49');
  });

  it('shows monthly reset as date and time', () => {
    expect(formatResetTime(monthly, new Date('2026-05-05T11:05:00+08:00'))).toBe('2026-06-05 10:00');
  });
});

describe('usageTone', () => {
  it('uses normal below 75 percent', () => {
    expect(usageTone(74)).toBe('normal');
  });

  it('uses warning from 75 percent', () => {
    expect(usageTone(75)).toBe('warning');
  });

  it('uses danger from 90 percent', () => {
    expect(usageTone(90)).toBe('danger');
  });
});

describe('metricSubtitle', () => {
  it('shows MCP remaining and total values', () => {
    expect(metricSubtitle(monthly)).toBe('剩余 1000 / 总量 1000');
  });
});

describe('formatFetchedAt', () => {
  it('formats update time', () => {
    expect(formatFetchedAt(new Date('2026-05-05T11:05:41+08:00').getTime())).toBe('11:05');
  });
});
```

- [ ] **Step 5: Run frontend unit tests**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm test
```

Expected: formatter tests pass.

- [ ] **Step 6: Commit frontend support code**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add src/types.ts src/api.ts src/format.ts src/format.test.ts package.json package-lock.json
git commit -m "feat: add quota frontend data helpers"
```

Expected: one commit contains frontend types, wrappers, formatters, and tests.

## Task 7: Build Desktop Card UI

**Files:**
- Modify: `index.html`
- Modify: `src/main.ts`
- Modify: `src/style.css`

- [ ] **Step 1: Replace app shell HTML**

Modify `index.html` body to contain:

```html
<body>
  <main id="app"></main>
  <script type="module" src="/src/main.ts"></script>
</body>
```

- [ ] **Step 2: Implement the card UI**

Replace `src/main.ts` with:

```ts
import './style.css';
import {
  clearBigModelCredentials,
  fetchQuotaSnapshot,
  getCredentialStatus,
  saveBigModelCredentials,
} from './api';
import { formatFetchedAt, formatResetTime, metricSubtitle, usageTone } from './format';
import type { CredentialStatus, CredentialsInput, LoadState, QuotaSnapshot } from './types';

const REFRESH_INTERVAL_MS = 60_000;

interface AppViewState {
  loadState: LoadState;
  snapshot: QuotaSnapshot | null;
  error: string;
  credentialStatus: CredentialStatus | null;
  settingsOpen: boolean;
  refreshTimer: number | null;
}

const state: AppViewState = {
  loadState: 'idle',
  snapshot: null,
  error: '',
  credentialStatus: null,
  settingsOpen: false,
  refreshTimer: null,
};

const app = document.querySelector<HTMLDivElement>('#app');
if (!app) {
  throw new Error('app root is missing');
}

boot();

async function boot(): Promise<void> {
  render();
  try {
    state.credentialStatus = await getCredentialStatus();
    if (!hasCompleteCredentials(state.credentialStatus)) {
      state.loadState = 'needs_credentials';
      state.settingsOpen = true;
      render();
      return;
    }
    await refreshQuota();
    startAutoRefresh();
  } catch (error) {
    state.loadState = 'error';
    state.error = readableError(error);
    render();
  }
}

function startAutoRefresh(): void {
  if (state.refreshTimer !== null) {
    window.clearInterval(state.refreshTimer);
  }
  state.refreshTimer = window.setInterval(() => {
    void refreshQuota({ keepPreviousData: true });
  }, REFRESH_INTERVAL_MS);
}

async function refreshQuota(options: { keepPreviousData?: boolean } = {}): Promise<void> {
  state.loadState = options.keepPreviousData && state.snapshot ? 'ready' : 'loading';
  state.error = '';
  render();

  try {
    state.snapshot = await fetchQuotaSnapshot();
    state.loadState = 'ready';
  } catch (error) {
    state.error = readableError(error);
    state.loadState = state.snapshot ? 'ready' : 'error';
  }

  render();
}

function render(): void {
  app.innerHTML = `
    <section class="card" aria-label="智谱 Coding Plan 桌面卡片">
      <header class="card-header" data-tauri-drag-region>
        <div data-tauri-drag-region>
          <p class="eyebrow" data-tauri-drag-region>智谱 BigModel</p>
          <h1 data-tauri-drag-region>Coding Plan</h1>
        </div>
        <div class="actions">
          <button class="icon-button" id="refreshButton" title="刷新额度" aria-label="刷新额度">↻</button>
          <button class="icon-button" id="settingsButton" title="设置凭据" aria-label="设置凭据">⚙</button>
        </div>
      </header>
      ${renderBody()}
    </section>
  `;

  app.querySelector<HTMLButtonElement>('#refreshButton')?.addEventListener('click', () => {
    void refreshQuota({ keepPreviousData: true });
  });
  app.querySelector<HTMLButtonElement>('#settingsButton')?.addEventListener('click', () => {
    state.settingsOpen = !state.settingsOpen;
    render();
  });
  app.querySelector<HTMLFormElement>('#credentialsForm')?.addEventListener('submit', handleCredentialSubmit);
  app.querySelector<HTMLButtonElement>('#clearCredentialsButton')?.addEventListener('click', () => {
    void handleClearCredentials();
  });
}

function renderBody(): string {
  const status = renderStatus();
  const metrics = state.snapshot ? renderMetrics(state.snapshot) : renderEmptyMetrics();
  const settings = state.settingsOpen ? renderSettings() : '';
  return `
    ${status}
    ${metrics}
    ${settings}
  `;
}

function renderStatus(): string {
  if (state.loadState === 'loading') {
    return `<p class="status">正在刷新额度</p>`;
  }

  if (state.error) {
    return `<p class="status status-error">${escapeHtml(state.error)}</p>`;
  }

  if (state.snapshot) {
    return `
      <div class="meta-row">
        <span>套餐 ${escapeHtml(state.snapshot.level)}</span>
        <span>更新于 ${formatFetchedAt(state.snapshot.fetchedAt)}</span>
      </div>
    `;
  }

  if (state.loadState === 'needs_credentials') {
    return `<p class="status status-error">请先填写 Cookie、Authorization 和 User-Agent</p>`;
  }

  return `<p class="status">等待初始化</p>`;
}

function renderMetrics(snapshot: QuotaSnapshot): string {
  return `
    <div class="metrics">
      ${snapshot.metrics.map(renderMetric).join('')}
    </div>
  `;
}

function renderMetric(metric: QuotaSnapshot['metrics'][number]): string {
  const tone = usageTone(metric.percentage);
  return `
    <article class="metric metric-${tone}">
      <div class="metric-top">
        <h2>${escapeHtml(metric.label)}</h2>
        <strong>${metric.percentage}<span>%</span></strong>
      </div>
      <div class="bar" aria-label="${escapeHtml(metric.label)} ${metric.percentage}% 已使用">
        <span style="width: ${Math.min(Math.max(metric.percentage, 0), 100)}%"></span>
      </div>
      <div class="metric-bottom">
        <span>${escapeHtml(metricSubtitle(metric))}</span>
        <span>重置 ${formatResetTime(metric)}</span>
      </div>
    </article>
  `;
}

function renderEmptyMetrics(): string {
  return `
    <div class="metrics">
      <article class="metric skeleton"></article>
      <article class="metric skeleton"></article>
      <article class="metric skeleton"></article>
    </div>
  `;
}

function renderSettings(): string {
  return `
    <form class="settings" id="credentialsForm">
      <label>
        <span>Cookie</span>
        <textarea name="cookie" rows="3" autocomplete="off" spellcheck="false"></textarea>
      </label>
      <label>
        <span>Authorization</span>
        <input name="authorization" type="password" autocomplete="off" spellcheck="false" />
      </label>
      <label>
        <span>User-Agent</span>
        <input name="userAgent" type="text" autocomplete="off" spellcheck="false" />
      </label>
      <div class="settings-actions">
        <button type="submit">保存并刷新</button>
        <button type="button" id="clearCredentialsButton">清除</button>
      </div>
    </form>
  `;
}

async function handleCredentialSubmit(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const form = event.currentTarget as HTMLFormElement;
  const data = new FormData(form);
  const input: CredentialsInput = {
    cookie: String(data.get('cookie') ?? ''),
    authorization: String(data.get('authorization') ?? ''),
    userAgent: String(data.get('userAgent') ?? ''),
  };

  try {
    state.credentialStatus = await saveBigModelCredentials(input);
    state.settingsOpen = false;
    await refreshQuota();
    startAutoRefresh();
  } catch (error) {
    state.error = readableError(error);
    state.loadState = 'needs_credentials';
    render();
  }
}

async function handleClearCredentials(): Promise<void> {
  try {
    state.credentialStatus = await clearBigModelCredentials();
    state.snapshot = null;
    state.loadState = 'needs_credentials';
    state.settingsOpen = true;
    render();
  } catch (error) {
    state.error = readableError(error);
    render();
  }
}

function hasCompleteCredentials(status: CredentialStatus): boolean {
  return status.hasCookie && status.hasAuthorization && status.hasUserAgent;
}

function readableError(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  return '刷新失败';
}

function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#039;');
}
```

- [ ] **Step 3: Implement desktop card styles**

Replace `src/style.css` with:

```css
:root {
  font-family: Inter, "Segoe UI", "Microsoft YaHei", system-ui, sans-serif;
  color: #1a1d24;
  background: transparent;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
}

* {
  box-sizing: border-box;
}

html,
body,
#app {
  width: 100%;
  min-height: 100%;
  margin: 0;
}

body {
  background: transparent;
  overflow: hidden;
}

button,
input,
textarea {
  font: inherit;
}

.card {
  width: min(100vw, 380px);
  min-height: 420px;
  margin: 0;
  padding: 18px;
  border: 1px solid rgba(20, 24, 33, 0.1);
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.92);
  box-shadow: 0 20px 48px rgba(16, 24, 40, 0.18);
  backdrop-filter: blur(18px);
}

.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 52px;
  user-select: none;
}

.eyebrow {
  margin: 0 0 4px;
  color: #667085;
  font-size: 12px;
  line-height: 1.2;
}

h1,
h2,
p {
  margin: 0;
}

h1 {
  font-size: 22px;
  line-height: 1.1;
  letter-spacing: 0;
}

.actions {
  display: flex;
  gap: 8px;
}

.icon-button {
  width: 34px;
  height: 34px;
  border: 1px solid rgba(20, 24, 33, 0.1);
  border-radius: 10px;
  background: #ffffff;
  color: #1d2939;
  cursor: pointer;
}

.icon-button:hover {
  background: #f3f6fb;
}

.status,
.meta-row {
  margin-top: 14px;
  color: #667085;
  font-size: 13px;
  line-height: 1.5;
}

.status-error {
  color: #b42318;
}

.meta-row {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}

.metrics {
  display: grid;
  gap: 12px;
  margin-top: 16px;
}

.metric {
  min-height: 112px;
  padding: 14px;
  border: 1px solid rgba(20, 24, 33, 0.08);
  border-radius: 12px;
  background: #ffffff;
}

.metric-top {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.metric h2 {
  max-width: 190px;
  color: #1d2939;
  font-size: 15px;
  font-weight: 650;
  line-height: 1.35;
}

.metric strong {
  display: inline-flex;
  align-items: baseline;
  gap: 2px;
  color: #101828;
  font-size: 28px;
  line-height: 1;
}

.metric strong span {
  font-size: 14px;
  color: #667085;
}

.bar {
  height: 8px;
  margin-top: 16px;
  overflow: hidden;
  border-radius: 999px;
  background: #eef2f6;
}

.bar span {
  display: block;
  height: 100%;
  min-width: 3px;
  border-radius: inherit;
  background: #1f66ff;
}

.metric-warning .bar span {
  background: #f79009;
}

.metric-danger .bar span {
  background: #d92d20;
}

.metric-bottom {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-top: 12px;
  color: #667085;
  font-size: 12px;
  line-height: 1.4;
}

.skeleton {
  background: linear-gradient(90deg, #f2f4f7, #ffffff, #f2f4f7);
}

.settings {
  display: grid;
  gap: 12px;
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid rgba(20, 24, 33, 0.08);
}

.settings label {
  display: grid;
  gap: 6px;
  color: #344054;
  font-size: 12px;
}

.settings input,
.settings textarea {
  width: 100%;
  border: 1px solid #d0d5dd;
  border-radius: 10px;
  padding: 9px 10px;
  color: #101828;
  background: #ffffff;
  resize: vertical;
}

.settings-actions {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 10px;
}

.settings-actions button {
  min-height: 36px;
  border: 0;
  border-radius: 10px;
  padding: 0 14px;
  background: #1f66ff;
  color: #ffffff;
  cursor: pointer;
}

.settings-actions button[type="button"] {
  border: 1px solid #d0d5dd;
  background: #ffffff;
  color: #344054;
}
```

- [ ] **Step 4: Run frontend checks**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm test
npm run build
```

Expected: tests and build pass.

- [ ] **Step 5: Commit UI**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add index.html src/main.ts src/style.css
git commit -m "feat: render desktop quota card"
```

Expected: one commit contains the interactive card UI.

## Task 8: End-To-End Desktop Verification

**Files:**
- Modify only files needed to fix defects found during verification.

- [ ] **Step 1: Run full automated checks**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm test
npm run build
cd src-tauri
cargo test
```

Expected: all checks pass.

- [ ] **Step 2: Start the desktop app**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm run tauri dev
```

Expected: a small transparent desktop card opens.

- [ ] **Step 3: Configure credentials manually**

In the app settings form, paste:

```text
Cookie: value copied from the BigModel `limit` request
Authorization: value copied from the BigModel `limit` request
User-Agent: value copied from the BigModel `limit` request
```

Expected: after saving, the card shows three quota rows.

- [ ] **Step 4: Verify displayed values against BigModel page**

Compare the app with the BigModel web page:

```text
每5小时使用额度 percentage matches the web page
每周使用额度 percentage matches the web page
MCP 每月额度 percentage matches the web page
重置时间 matches local-time display from the web page
```

Expected: values match the page after clicking refresh in both places.

- [ ] **Step 5: Verify expired credential behavior**

Clear credentials in the app, then click refresh.

Expected:

```text
The app shows a credential configuration message.
The app does not crash.
No quota cards display stale data as fresh data.
```

- [ ] **Step 6: Build Windows installer**

Run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
npm run tauri build
```

Expected: Tauri produces a Windows installer under `src-tauri\target\release\bundle`.

- [ ] **Step 7: Commit verification fixes**

If verification required code changes, run:

```powershell
cd D:\AiProgram\zhipu-codingplan-card
git add .
git commit -m "fix: finalize desktop quota card verification"
```

Expected: verification fixes are recorded in a focused commit.

## Self-Review

Spec coverage:

```text
Windows desktop independent app: Task 1, Task 5, Task 8
Tauri implementation: Task 1, Task 5
Manual Cookie and Authorization configuration: Task 3, Task 5, Task 7
GET quota endpoint integration: Task 4
Stable quota metric mapping: Task 2
Three quota cards: Task 7
Manual and automatic refresh: Task 7
Secure credential storage: Task 3
Authentication failure handling: Task 4, Task 5, Task 7, Task 8
Verification workflow: Task 8
```

Placeholder scan:

```text
No unresolved placeholder markers are present.
Every task has exact paths, commands, and expected outcomes.
The only conditional instruction is the scaffolded crate-name adjustment, which depends on the generated Cargo package name and has a precise decision rule.
```

Type consistency:

```text
Rust command names match frontend invoke names.
Rust serde camelCase output matches TypeScript interfaces.
Quota metric IDs use snake_case consistently between Rust serde output and TypeScript union types.
```
