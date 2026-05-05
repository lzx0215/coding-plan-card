use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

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
