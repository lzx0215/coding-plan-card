pub mod api;
pub mod commands;
pub mod credentials;
pub mod quota;

use api::QuotaClient;
use commands::{
    clear_bigmodel_credentials, fetch_quota_snapshot, get_credential_status,
    save_bigmodel_credentials, AppState,
};
use credentials::FileSecretStore;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            app.manage(AppState {
                secret_store: Arc::new(FileSecretStore::new(data_dir)),
                quota_client: QuotaClient::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            save_bigmodel_credentials,
            get_credential_status,
            clear_bigmodel_credentials,
            fetch_quota_snapshot
        ])
        .run(tauri::generate_context!())
        .expect("error while running zhipu coding plan card");
}
