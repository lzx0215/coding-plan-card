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
