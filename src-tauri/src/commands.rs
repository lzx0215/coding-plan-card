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
    save_credentials(state.secret_store.as_ref(), input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_credential_status(state: State<'_, AppState>) -> Result<CredentialStatus, String> {
    credential_status(state.secret_store.as_ref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_bigmodel_credentials(state: State<'_, AppState>) -> Result<CredentialStatus, String> {
    clear_credentials(state.secret_store.as_ref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_quota_snapshot(state: State<'_, AppState>) -> Result<QuotaSnapshot, String> {
    let credentials = load_credentials(state.secret_store.as_ref())
        .map_err(|e| e.to_string())?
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
