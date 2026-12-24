use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::brand_profile::{BrandProfile, BrandRepository};
use crate::domain::port::Result;

const FIND_BRAND: &str = "SELECT countries FROM type::record('brands', <string>$workspace_id)";
const SAVE_COUNTRIES: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    countries = $countries, created_at = created_at ?? time::now(), updated_at = time::now()";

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
}
