mod account_repo;
mod ad_group_query;
mod ad_page;
mod ad_types;
mod answer_repo;
mod bookmark_repo;
mod brand_query;
mod brand_repo;
mod folder_repo;
mod hash_id;
mod image_index;
mod inflight_lock;
mod job_query;
mod job_repo;
mod marketing_page;
mod marketing_repo;
mod niche_query;
mod product_save;
mod response_cache;
mod search_repo;
mod shop_order;
mod shop_query;
mod shop_repo;
mod shop_stats;
mod tenant_repo;
mod text_where;
mod usage_repo;
mod video_repo;

pub use account_repo::SurrealAccountRepository;
pub use ad_types::save_missing_types;
pub use brand_repo::SurrealBrandRepository;
pub use folder_repo::SurrealFolderRepository;
pub use inflight_lock::SurrealInflightLock;
pub use job_repo::SurrealJobRepository;
pub use marketing_repo::SurrealMarketingRepository;
pub use response_cache::SurrealResponseCache;
pub use search_repo::SurrealSearchRepository;
pub use shop_repo::SurrealShopRepository;
pub use tenant_repo::SurrealTenantRepository;
pub use usage_repo::SurrealUsageRepository;
pub use video_repo::SurrealVideoRepository;

use serde::de::DeserializeOwned;
use serde_json::Value;
use surrealdb::engine::any::Any;
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

use crate::domain::error::DomainError;
use crate::domain::port::Result;

const SCHEMA: &str = include_str!("schema.surql");
const ROW_FIELDS: &str = "*, record::id(id) AS id";
const GIFT_WHERE: &str = "(price = 0 OR string::contains(string::lowercase(title), 'gift card') \
    OR string::contains(string::lowercase(title), 'free gift'))";

#[derive(Debug, Clone)]
pub struct SurrealConfig {
    pub url: String,
    pub namespace: String,
    pub database: String,
    pub username: String,
    pub password: String,
}

impl SurrealConfig {
    pub fn from_env() -> Result<Self> {
        let read = |key: &str, default: Option<&str>| {
            std::env::var(key)
                .ok()
                .filter(|value| !value.is_empty())
                .or_else(|| default.map(str::to_string))
                .ok_or_else(|| {
                    DomainError::InvalidInput(format!("Set the {key} environment variable."))
                })
        };
        Ok(Self {
            url: read("SURREAL_URL", None)?,
            namespace: read("SURREAL_NS", Some("kilat"))?,
            database: read("SURREAL_DB", Some("main"))?,
            username: read("SURREAL_USER", Some("root"))?,
            password: read("SURREAL_PASS", None)?,
        })
    }
}

#[derive(Clone)]
pub struct SurrealStore {
    db: Surreal<Any>,
}

impl SurrealStore {
    pub async fn connect(config: &SurrealConfig) -> Result<Self> {
        validate_name(&config.namespace)?;
        validate_name(&config.database)?;
        let db = surrealdb::engine::any::connect(config.url.as_str())
            .await
            .map_err(map_surreal_error)?;
        let credentials = Root {
            username: config.username.clone(),
            password: config.password.clone(),
        };
        db.signin(credentials).await.map_err(map_surreal_error)?;
        let setup = format!(
            "DEFINE NAMESPACE IF NOT EXISTS {namespace}; USE NS {namespace}; \
             DEFINE DATABASE IF NOT EXISTS {database};",
            namespace = config.namespace,
            database = config.database,
        );
        db.query(setup)
            .await
            .and_then(surrealdb::IndexedResults::check)
            .map_err(map_surreal_error)?;
        db.use_ns(config.namespace.as_str())
            .use_db(config.database.as_str())
            .await
            .map_err(map_surreal_error)?;
        let store = Self { db };
        store.save_schema().await?;
        Ok(store)
    }

    pub async fn save_schema(&self) -> Result<()> {
        self.run(SCHEMA, Value::Null).await
    }

    pub async fn validate_health(&self) -> Result<()> {
        self.db.health().await.map_err(map_surreal_error)
    }

    pub(crate) async fn load_value(&self, query: &str, vars: Value) -> Result<Value> {
        let mut request = self.db.query(query);
        if let Value::Object(_) = vars {
            request = request.bind(vars);
        }
        let mut answer = request.await.map_err(map_surreal_error)?;
        let last = answer.num_statements().saturating_sub(1);
        let mut errors = answer.take_errors();
        if let Some(error) = errors.drain().map(|(_, error)| error).next() {
            return Err(map_surreal_error(error));
        }
        let value: surrealdb::types::Value = answer.take(last).map_err(map_surreal_error)?;
        Ok(value.into_json_value())
    }

    pub(crate) async fn load_rows<T: DeserializeOwned>(
        &self,
        query: &str,
        vars: Value,
    ) -> Result<Vec<T>> {
        let rows = match self.load_value(query, vars).await? {
            Value::Null => Vec::new(),
            Value::Array(items) => items,
            single => vec![single],
        };
        rows.into_iter().map(read_row).collect()
    }

    pub(crate) async fn find_row<T: DeserializeOwned>(
        &self,
        query: &str,
        vars: Value,
    ) -> Result<Option<T>> {
        Ok(self.load_rows(query, vars).await?.into_iter().next())
    }

    pub(crate) async fn load_count(&self, query: &str, vars: Value) -> Result<i64> {
        let value = self.load_value(query, vars).await?;
        let first = match value {
            Value::Array(items) => items.into_iter().next().unwrap_or(Value::Null),
            single => single,
        };
        Ok(first.as_i64().unwrap_or(0))
    }

    pub async fn run(&self, query: &str, vars: Value) -> Result<()> {
        self.load_value(query, vars).await.map(|_| ())
    }
}

fn read_row<T: DeserializeOwned>(row: Value) -> Result<T> {
    serde_json::from_value(row).map_err(|err| {
        DomainError::Internal(anyhow::anyhow!(
            "A SurrealDB row did not match the domain type: {err}. Check the stored fields."
        ))
    })
}

fn validate_name(name: &str) -> Result<()> {
    let is_valid = !name.is_empty()
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    if is_valid {
        return Ok(());
    }
    Err(DomainError::InvalidInput(format!(
        "The SurrealDB name \"{name}\" is not valid. Use letters, digits and underscores."
    )))
}

#[expect(clippy::needless_pass_by_value)]
pub(crate) fn map_surreal_error(err: surrealdb::Error) -> DomainError {
    if err.is_already_exists() {
        return DomainError::AlreadyExists(err.message().to_string());
    }
    DomainError::Internal(anyhow::anyhow!(
        "The SurrealDB query failed: {}. Read the SurrealDB log and correct the query or the data.",
        err.message()
    ))
}

pub(crate) fn validate_found(count: usize, entity: &str, id: uuid::Uuid) -> Result<()> {
    if count == 0 {
        return Err(DomainError::NotFound(format!("{entity} {id}")));
    }
    Ok(())
}
