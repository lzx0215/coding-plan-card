# API Key Quota Query Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace cookie-based Zhipu Coding Plan quota querying with official API-key Authorization querying while keeping the current quota card behavior.

**Architecture:** The app will store one secret, `apiKey`, instead of browser `Cookie + Authorization + User-Agent`. The Rust quota client will keep using the existing official monitor endpoint shape and parser, but its request headers will match the official `glm-plan-usage` plugin: `Authorization: <API_KEY>` without cookies. The frontend settings panel will collect one API key and keep the existing refresh/card flow.

**Tech Stack:** Tauri 2, Rust, reqwest, serde, httpmock, TypeScript, Vite, Vitest.

---

## File Structure

- Modify `src-tauri/src/credentials.rs`: replace the credential model and storage keys with `apiKey`; clear old cookie-based keys for compatibility cleanup.
- Modify `src-tauri/src/api.rs`: send `Authorization` only, plus JSON/language headers; update tests to assert no cookie is required.
- Modify `src/types.ts`: change `CredentialsInput` and `CredentialStatus` to API-key shapes.
- Create `src/credentials.ts`: isolate frontend credential helpers so the form/status logic is testable without importing `main.ts`.
- Create `src/credentials.test.ts`: cover API-key form parsing and status completion logic.
- Modify `src/main.ts`: render the one-field API-key settings form and use the helper.
- Modify `README.md`: document API-key setup and remove the implication that browser Cookie is required.

## Official API Basis

Use the same endpoints and authentication style as the official Zhipu/Z.ai usage plugin:

```text
GET https://open.bigmodel.cn/api/monitor/usage/quota/limit
Authorization: <ANTHROPIC_AUTH_TOKEN or API Key>
Accept-Language: zh-CN,zh
Content-Type: application/json
```

Keep `quota/limit` as the first implementation target. Do not add `model-usage` or `tool-usage` in this plan; those belong in a later "daily usage/details" feature.

---

### Task 1: Backend Credential Model

**Files:**
- Modify: `D:\aiproject\coding-plan-card\src-tauri\src\credentials.rs`

- [ ] **Step 1: Update credential tests first**

Replace the existing `saves_and_loads_credentials`, `rejects_empty_cookie`, and `clears_credentials` tests with API-key equivalents, and add a legacy cleanup assertion:

```rust
#[test]
fn saves_and_loads_api_key_credentials() {
    let store = MemorySecretStore::default();

    let status = save_credentials(
        &store,
        CredentialsInput {
            api_key: " sk-test ".to_string(),
        },
    )
    .unwrap();

    assert_eq!(status, CredentialStatus { has_api_key: true });

    let loaded = load_credentials(&store).unwrap().unwrap();
    assert_eq!(loaded.api_key, "sk-test");
}

#[test]
fn rejects_empty_api_key() {
    let store = MemorySecretStore::default();

    let error = save_credentials(
        &store,
        CredentialsInput {
            api_key: " ".to_string(),
        },
    )
    .unwrap_err();

    assert_eq!(error, CredentialError::EmptyApiKey);
}

#[test]
fn clears_api_key_and_legacy_credentials() {
    let store = MemorySecretStore::default();

    save_credentials(
        &store,
        CredentialsInput {
            api_key: "sk-test".to_string(),
        },
    )
    .unwrap();
    store.set("bigmodel-cookie", "session=abc").unwrap();
    store.set("bigmodel-authorization", "Bearer browser-token").unwrap();
    store.set("bigmodel-user-agent", "Mozilla/5.0").unwrap();

    let status = clear_credentials(&store).unwrap();

    assert_eq!(status, CredentialStatus { has_api_key: false });
    assert_eq!(store.get("bigmodel-api-key").unwrap(), None);
    assert_eq!(store.get("bigmodel-cookie").unwrap(), None);
    assert_eq!(store.get("bigmodel-authorization").unwrap(), None);
    assert_eq!(store.get("bigmodel-user-agent").unwrap(), None);
}
```

- [ ] **Step 2: Run the focused Rust test and confirm it fails**

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml credentials
```

Expected: compile failures for missing `api_key`, `has_api_key`, and `EmptyApiKey` because the implementation still uses the old cookie fields.

- [ ] **Step 3: Implement the API-key credential model**

Change the top of `credentials.rs` to use one active key and retain legacy key constants for cleanup:

```rust
const API_KEY_KEY: &str = "bigmodel-api-key";
const LEGACY_COOKIE_KEY: &str = "bigmodel-cookie";
const LEGACY_AUTHORIZATION_KEY: &str = "bigmodel-authorization";
const LEGACY_USER_AGENT_KEY: &str = "bigmodel-user-agent";

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialsInput {
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialStatus {
    pub has_api_key: bool,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CredentialError {
    #[error("api key is empty")]
    EmptyApiKey,
    #[error("credential store failed: {0}")]
    Store(String),
}
```

Replace `save_credentials`, `load_credentials`, `credential_status`, and `clear_credentials` with:

```rust
pub fn save_credentials(
    store: &dyn SecretStore,
    input: CredentialsInput,
) -> Result<CredentialStatus, CredentialError> {
    let api_key = input.api_key.trim();

    if api_key.is_empty() {
        return Err(CredentialError::EmptyApiKey);
    }

    store.set(API_KEY_KEY, api_key)?;
    store.delete(LEGACY_COOKIE_KEY)?;
    store.delete(LEGACY_AUTHORIZATION_KEY)?;
    store.delete(LEGACY_USER_AGENT_KEY)?;

    credential_status(store)
}

pub fn load_credentials(store: &dyn SecretStore) -> Result<Option<CredentialsInput>, CredentialError> {
    Ok(store
        .get(API_KEY_KEY)?
        .map(|api_key| CredentialsInput { api_key }))
}

pub fn credential_status(store: &dyn SecretStore) -> Result<CredentialStatus, CredentialError> {
    Ok(CredentialStatus {
        has_api_key: store.get(API_KEY_KEY)?.is_some(),
    })
}

pub fn clear_credentials(store: &dyn SecretStore) -> Result<CredentialStatus, CredentialError> {
    store.delete(API_KEY_KEY)?;
    store.delete(LEGACY_COOKIE_KEY)?;
    store.delete(LEGACY_AUTHORIZATION_KEY)?;
    store.delete(LEGACY_USER_AGENT_KEY)?;
    credential_status(store)
}
```

- [ ] **Step 4: Run the focused Rust test and confirm it passes**

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml credentials
```

Expected: credential tests pass.

- [ ] **Step 5: Commit**

```powershell
git add src-tauri/src/credentials.rs
git commit -m "refactor: store zhipu api key credentials"
```

---

### Task 2: Backend Quota Client Headers

**Files:**
- Modify: `D:\aiproject\coding-plan-card\src-tauri\src\api.rs`

- [ ] **Step 1: Update API client tests first**

In `api.rs`, change the test helper to:

```rust
fn credentials() -> CredentialsInput {
    CredentialsInput {
        api_key: "sk-test".to_string(),
    }
}
```

In `sends_required_auth_headers_and_parses_snapshot`, change the mock header expectations to:

```rust
when.method(GET)
    .path("/api/monitor/usage/quota/limit")
    .header("authorization", "sk-test")
    .header("accept-language", "zh-CN,zh")
    .header("content-type", "application/json");
```

- [ ] **Step 2: Run the focused Rust test and confirm it fails**

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml api
```

Expected: compile failures or mock failures because `build_headers` still requires cookie and user-agent fields.

- [ ] **Step 3: Implement API-key-only headers**

Change the import line in `api.rs` from:

```rust
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, COOKIE, USER_AGENT};
```

to:

```rust
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_LANGUAGE, AUTHORIZATION, CONTENT_TYPE};
```

Replace `build_headers` with:

```rust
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
```

Keep `DEFAULT_ENDPOINT` unchanged:

```rust
pub const DEFAULT_ENDPOINT: &str = "https://open.bigmodel.cn/api/monitor/usage/quota/limit";
```

- [ ] **Step 4: Run the focused Rust test and confirm it passes**

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml api
```

Expected: API client tests pass and the mock confirms `Authorization` is sent without cookie requirements.

- [ ] **Step 5: Commit**

```powershell
git add src-tauri/src/api.rs
git commit -m "refactor: query quota with api key authorization"
```

---

### Task 3: Frontend Credential Types And Helpers

**Files:**
- Modify: `D:\aiproject\coding-plan-card\src\types.ts`
- Create: `D:\aiproject\coding-plan-card\src\credentials.ts`
- Create: `D:\aiproject\coding-plan-card\src\credentials.test.ts`

- [ ] **Step 1: Update TypeScript types**

In `src/types.ts`, replace the credential interfaces with:

```ts
export interface CredentialsInput {
  apiKey: string;
}

export interface CredentialStatus {
  hasApiKey: boolean;
}
```

- [ ] **Step 2: Create failing helper tests**

Create `src/credentials.test.ts`:

```ts
import { describe, expect, it } from 'vitest';
import { credentialsInputFromFormData, hasCompleteCredentials } from './credentials';

describe('hasCompleteCredentials', () => {
  it('requires an API key', () => {
    expect(hasCompleteCredentials({ hasApiKey: true })).toBe(true);
    expect(hasCompleteCredentials({ hasApiKey: false })).toBe(false);
  });
});

describe('credentialsInputFromFormData', () => {
  it('reads apiKey from settings form data', () => {
    const data = new FormData();
    data.set('apiKey', 'sk-test');

    expect(credentialsInputFromFormData(data)).toEqual({ apiKey: 'sk-test' });
  });

  it('uses an empty string when apiKey is missing', () => {
    expect(credentialsInputFromFormData(new FormData())).toEqual({ apiKey: '' });
  });
});
```

- [ ] **Step 3: Run the frontend tests and confirm they fail**

Run:

```powershell
npm run test
```

Expected: Vitest fails because `src/credentials.ts` does not exist yet.

- [ ] **Step 4: Implement frontend credential helpers**

Create `src/credentials.ts`:

```ts
import type { CredentialStatus, CredentialsInput } from './types';

export function hasCompleteCredentials(status: CredentialStatus): boolean {
  return status.hasApiKey;
}

export function credentialsInputFromFormData(data: FormData): CredentialsInput {
  return {
    apiKey: String(data.get('apiKey') ?? ''),
  };
}
```

- [ ] **Step 5: Run the frontend tests and confirm they pass**

Run:

```powershell
npm run test
```

Expected: all Vitest tests pass, including the new credential helper tests.

- [ ] **Step 6: Commit**

```powershell
git add src/types.ts src/credentials.ts src/credentials.test.ts
git commit -m "refactor: model frontend credentials as api key"
```

---

### Task 4: Frontend Settings UI

**Files:**
- Modify: `D:\aiproject\coding-plan-card\src\main.ts`

- [ ] **Step 1: Update imports**

Add the helper import:

```ts
import { credentialsInputFromFormData, hasCompleteCredentials } from './credentials';
```

Remove `CredentialsInput` from the type import:

```ts
import type { CredentialStatus, LoadState, QuotaSnapshot } from './types';
```

- [ ] **Step 2: Shrink the settings window**

Change:

```ts
const SETTINGS_SIZE = new LogicalSize(260, 320);
```

to:

```ts
const SETTINGS_SIZE = new LogicalSize(260, 210);
```

- [ ] **Step 3: Replace the settings form markup**

Replace `renderSettings()` with:

```ts
function renderSettings(): string {
  return `
    <form class="settings" id="credentialsForm">
      <label>
        <span>智谱 API Key</span>
        <input name="apiKey" type="password" autocomplete="off" spellcheck="false" />
      </label>
      <div class="settings-actions">
        <button type="submit">保存</button>
        <button type="button" id="clearCredentialsButton">清除</button>
      </div>
    </form>
  `;
}
```

- [ ] **Step 4: Update submit handling**

Replace the manual `FormData` object mapping in `handleCredentialSubmit`:

```ts
const input: CredentialsInput = {
  cookie: String(data.get('cookie') ?? ''),
  authorization: String(data.get('authorization') ?? ''),
  userAgent: String(data.get('userAgent') ?? ''),
};
```

with:

```ts
const input = credentialsInputFromFormData(data);
```

- [ ] **Step 5: Remove the local duplicate status helper**

Delete this function from `main.ts` because it now lives in `src/credentials.ts`:

```ts
function hasCompleteCredentials(status: CredentialStatus): boolean {
  return status.hasCookie && status.hasAuthorization && status.hasUserAgent;
}
```

- [ ] **Step 6: Run frontend tests**

Run:

```powershell
npm run test
```

Expected: all Vitest tests pass.

- [ ] **Step 7: Commit**

```powershell
git add src/main.ts
git commit -m "refactor: collect zhipu api key in settings"
```

---

### Task 5: README Credential Documentation

**Files:**
- Modify: `D:\aiproject\coding-plan-card\README.md`

- [ ] **Step 1: Add API-key setup instructions**

Add this section before `## 打开方式`:

```markdown
## API Key 配置

本项目通过智谱 Coding Plan 的 API Key 查询额度，不需要复制浏览器 Cookie。

打开桌面应用后，点击右上角设置按钮，填写智谱 API Key 并保存。保存后应用会调用：

```text
https://open.bigmodel.cn/api/monitor/usage/quota/limit
```

当前卡片展示：

- 每 5 小时 Token 额度
- 每周 Token 额度
- MCP 每月额度
```

- [ ] **Step 2: Keep opening instructions aligned**

In `## 打开方式`, keep `npm run tauri dev` as the recommended path and leave browser preview documented only as frontend layout debugging. Do not mention Cookie in opening instructions.

- [ ] **Step 3: Commit**

```powershell
git add README.md
git commit -m "docs: document api key quota setup"
```

---

### Task 6: Full Verification

**Files:**
- Verify all modified files.

- [ ] **Step 1: Run Rust tests**

Run:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

Expected: all Rust tests pass, including `credentials`, `api`, and `quota` modules.

- [ ] **Step 2: Run frontend tests**

Run:

```powershell
npm run test
```

Expected: all Vitest tests pass.

- [ ] **Step 3: Run TypeScript/Vite build**

Run:

```powershell
npm run build
```

Expected: TypeScript compilation and Vite build complete without errors.

- [ ] **Step 4: Manual app smoke test**

Run:

```powershell
npm run tauri dev
```

Expected:

- The app opens a Tauri desktop window.
- Settings shows one `智谱 API Key` field.
- Saving an empty value shows `api key is empty`.
- Saving a real Coding Plan API Key lets the card fetch and show the existing three quota metrics.

- [ ] **Step 5: Final diff review**

Run:

```powershell
git diff --stat
git diff -- src-tauri/src/credentials.rs src-tauri/src/api.rs src/types.ts src/credentials.ts src/credentials.test.ts src/main.ts README.md
```

Expected: the diff only contains API-key credential/query changes and the README update.

