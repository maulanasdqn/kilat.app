use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::brand_index::clean_name;
use crate::domain::brand_profile::{BrandProfile, BrandRepository};
use crate::domain::port::Result;

const FIND_BRAND: &str = "SELECT countries FROM type::record('brands', <string>$workspace_id)";
const SAVE_COUNTRIES: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    countries = $countries, created_at = created_at ?? time::now(), updated_at = time::now()";

const LIST_NAMES: &str = "SELECT VALUE name FROM brand_follows WHERE workspace_id = $workspace_id";
const SAVE_NAME: &str = "UPSERT type::record('brand_follows', [$workspace_id, $key]) SET \
    workspace_id = $workspace_id, name = $name, created_at = created_at ?? time::now()";
const DELETE_NAME: &str = "DELETE type::record('brand_follows', [$workspace_id, $key])";

pub struct SurrealBrandRepository {
    store: SurrealStore,
}

impl SurrealBrandRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl BrandRepository for SurrealBrandRepository {
    async fn find_brand(&self, workspace_id: Uuid) -> Result<BrandProfile> {
        let vars = json!({ "workspace_id": workspace_id });
        let found = self.store.find_row(FIND_BRAND, vars).await?;
        Ok(found.unwrap_or_default())
    }

    async fn save_countries(&self, workspace_id: Uuid, countries: &[String]) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "countries": countries });
        self.store.run(SAVE_COUNTRIES, vars).await
    }
    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_NAMES, vars).await
    }

    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let key = clean_name(name);
        let vars = json!({ "workspace_id": workspace_id, "key": key, "name": name });
        self.store.run(SAVE_NAME, vars).await
    }

    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "key": clean_name(name) });
        self.store.run(DELETE_NAME, vars).await
    }
}
