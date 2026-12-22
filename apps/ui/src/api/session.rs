use std::future::Future;

use dioxus::prelude::*;
use serde::Deserialize;
use serde::Serialize;

use crate::api::client::ApiError;

const STORAGE_KEY: &str = "kilat-connection";
const DEFAULT_API_URL: &str = "https://api.kilat.app";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    pub api_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub admin_key: String,
}

impl Default for Connection {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_API_URL.to_string(),
            api_key: String::new(),
            admin_key: String::new(),
        }
    }
}

impl Connection {
    pub fn has_api_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    pub fn has_admin_key(&self) -> bool {
        !self.admin_key.trim().is_empty()
    }
}

#[derive(Clone, Copy)]
pub struct Session {
    pub connection: Signal<Option<Connection>>,
}

impl Session {
    pub fn current(&self) -> Connection {
        (self.connection)().unwrap_or_default()
    }

    pub fn save(mut self, connection: Connection) {
        save_connection(&connection);
        self.connection.set(Some(connection));
    }
}

async fn load_connection() -> Connection {
    let script = format!("return localStorage.getItem('{STORAGE_KEY}') || '';");
    let stored = document::eval(&script)
        .join::<String>()
        .await
        .unwrap_or_default();
    serde_json::from_str(&stored).unwrap_or_default()
}

fn save_connection(connection: &Connection) {
    let stored = serde_json::to_string(connection).unwrap_or_default();
    let quoted = serde_json::to_string(&stored).unwrap_or_default();
    let script = format!("localStorage.setItem('{STORAGE_KEY}', {quoted});");
    let _ = document::eval(&script);
}

pub fn install_session() -> Session {
    let mut connection = use_signal(|| Option::<Connection>::None);
    use_effect(move || {
        spawn(async move {
            connection.set(Some(load_connection().await));
        });
    });
    use_context_provider(|| Session { connection })
}

pub fn use_session() -> Session {
    use_context::<Session>()
}

pub fn use_api<T, F, R>(fetch: F) -> Resource<Result<T, ApiError>>
where
    T: 'static,
    F: Fn(Connection) -> R + 'static,
    R: Future<Output = Result<T, ApiError>> + 'static,
{
    let session = use_session();
    use_resource(move || {
        let loaded = (session.connection)();
        let call = loaded.map(&fetch);
        async move {
            match call {
                Some(call) => call.await,
                None => std::future::pending().await,
            }
        }
    })
}
