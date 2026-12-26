mod account_repo;
mod ad_cards;
mod ad_group_query;
mod ad_page;
mod ad_save;
mod ad_types;
mod answer_repo;
mod ask_repo;
mod batch_repo;
mod billing_repo;
mod blog_repo;
mod bookmark_repo;
mod brand_query;
mod brand_repo;
mod brand_wait_repo;
mod config;
mod credit_repo;
mod delivery_repo;
mod device_repo;
mod email_change_repo;
mod fit_query;
mod folder_repo;
mod hash_id;
mod image_index;
mod inflight_lock;
mod job_query;
mod job_repo;
mod left_account_repo;
mod mail_choice_repo;
mod marketing_page;
mod marketing_repo;
mod move_mail_repo;
mod move_posts;
mod move_repo;
mod niche_query;
mod own_brand_repo;
mod phone_repo;
mod post_list;
mod post_repo;
mod price_drop;
mod product_save;
mod question_repo;
mod removed_brand_repo;
mod response_cache;
mod result_repo;
mod retry;
mod row_error;
mod scene_repo;
mod search_repo;
mod search_texts;
mod second_step_repo;
mod shop_order;
mod shop_query;
mod shop_repo;
mod shop_stats;
mod tenant_repo;
mod text_where;
mod usage_repo;
mod video_file_repo;
mod video_repo;

pub use account_repo::SurrealAccountRepository;
pub use ad_cards::save_stale_cards;
pub use ad_types::save_missing_types;
pub use billing_repo::SurrealBillingRepository;
pub use blog_repo::SurrealBlogRepository;
pub use brand_repo::SurrealBrandRepository;
pub use config::SurrealConfig;
pub use credit_repo::SurrealCreditRepository;
pub use folder_repo::SurrealFolderRepository;
pub use inflight_lock::SurrealInflightLock;
pub use job_repo::SurrealJobRepository;
pub use marketing_repo::SurrealMarketingRepository;
pub use move_repo::SurrealMoveRepository;
pub use post_repo::SurrealPostRepository;
pub use question_repo::SurrealQuestionRepository;
pub use response_cache::SurrealResponseCache;
pub(crate) use row_error::{map_surreal_error, validate_found, validate_name};
pub use scene_repo::SurrealSceneRepository;
pub use search_repo::SurrealSearchRepository;
pub use search_texts::save_missing_texts;
pub use shop_repo::SurrealShopRepository;
pub use tenant_repo::SurrealTenantRepository;
pub use usage_repo::SurrealUsageRepository;
pub use video_repo::SurrealVideoRepository;

use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;
use surrealdb::engine::any::Any;
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

use crate::domain::error::DomainError;
use crate::domain::port::Result;

const SCHEMA: &str = include_str!("schema.surql");
const SCHEMA_TRIES: u32 = 5;
const SCHEMA_PAUSE: Duration = Duration::from_millis(500);
const ROW_FIELDS: &str = "*, record::id(id) AS id";
const GIFT_WHERE: &str = "(price = 0 OR string::contains(string::lowercase(title), 'gift card') \
    OR string::contains(string::lowercase(title), 'free gift'))";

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
        store.start_schema().await?;
        Ok(store)
    }

    async fn start_schema(&self) -> Result<()> {
        for attempt in 1..SCHEMA_TRIES {
            let Err(error) = self.save_schema().await else {
                return Ok(());
            };
            tracing::warn!(attempt, %error, "The schema did not save. A second program can start now.");
            tokio::time::sleep(SCHEMA_PAUSE * attempt).await;
        }
        self.save_schema().await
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
