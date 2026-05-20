use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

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

pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<(), CredentialError>;
    fn get(&self, key: &str) -> Result<Option<String>, CredentialError>;
    fn delete(&self, key: &str) -> Result<(), CredentialError>;
}

pub struct FileSecretStore {
    dir: PathBuf,
}

impl FileSecretStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn file_path(&self) -> PathBuf {
        self.dir.join("credentials.json")
    }

    fn load_map(&self) -> Result<HashMap<String, String>, CredentialError> {
        let path = self.file_path();
        if !path.exists() {
            return Ok(HashMap::new());
        }
        let content =
            std::fs::read_to_string(&path).map_err(|e| CredentialError::Store(e.to_string()))?;
        serde_json::from_str(&content).map_err(|e| CredentialError::Store(e.to_string()))
    }
}

impl SecretStore for FileSecretStore {
    fn set(&self, key: &str, value: &str) -> Result<(), CredentialError> {
        let mut map = self.load_map().unwrap_or_default();
        map.insert(key.to_string(), value.to_string());
        let json =
            serde_json::to_string_pretty(&map).map_err(|e| CredentialError::Store(e.to_string()))?;
        std::fs::write(self.file_path(), json)
            .map_err(|e| CredentialError::Store(e.to_string()))?;
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<String>, CredentialError> {
        let map = self.load_map().unwrap_or_default();
        Ok(map.get(key).cloned())
    }

    fn delete(&self, key: &str) -> Result<(), CredentialError> {
        let mut map = self.load_map().unwrap_or_default();
        map.remove(key);
        if map.is_empty() {
            let _ = std::fs::remove_file(self.file_path());
        } else {
            let json = serde_json::to_string_pretty(&map)
                .map_err(|e| CredentialError::Store(e.to_string()))?;
            std::fs::write(self.file_path(), json)
                .map_err(|e| CredentialError::Store(e.to_string()))?;
        }
        Ok(())
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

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
}
