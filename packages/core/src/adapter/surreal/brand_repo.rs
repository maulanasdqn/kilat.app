use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::ad_fit::HiddenAd;
use crate::domain::brand_index::format_name_key;
use crate::domain::brand_profile::{BrandDetails, BrandProfile, BrandRepository};
use crate::domain::brand_voice::SavedVoice;
use crate::domain::port::Result;
use crate::domain::site_read::SiteRead;

const FIND_BRAND: &str = "SELECT * OMIT id, created_at, updated_at \
    FROM type::record('brands', <string>$workspace_id)";
const SAVE_COUNTRIES: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    countries = $countries, created_at = created_at ?? time::now(), updated_at = time::now()";
const SAVE_DETAILS: &str = "UPSERT type::record('brands', <string>$workspace_id) \
    MERGE object::extend($details, { updated_at: time::now() }); \
    UPDATE type::record('brands', <string>$workspace_id) SET created_at = created_at ?? time::now()";
const ADD_SITE_READ: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    site_reads = (site_reads ?? 0) + 1, created_at = created_at ?? time::now()";
const SAVE_SITE_READ: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    site_read = $read, created_at = created_at ?? time::now()";
const ADD_AD_SEARCH: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    ad_searches = (ad_searches ?? 0) + 1, created_at = created_at ?? time::now()";
const SAVE_VOICE: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    voice = $voice, created_at = created_at ?? time::now()";
const LIST_HIDDEN: &str = "SELECT ad_id, brand, product_type, created_at FROM hidden_ads \
    WHERE workspace_id = $workspace_id ORDER BY created_at DESC LIMIT 500";
const SAVE_HIDDEN: &str = "UPSERT type::record('hidden_ads', [$workspace_id, $ad.ad_id]) SET \
    workspace_id = $workspace_id, ad_id = $ad.ad_id, brand = $ad.brand, \
    product_type = $ad.product_type, created_at = created_at ?? time::now()";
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

    async fn save_details(&self, workspace_id: Uuid, details: &BrandDetails) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "details": details });
        self.store.run(SAVE_DETAILS, vars).await
    }

    async fn add_site_read(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.run(ADD_SITE_READ, vars).await
    }

    async fn save_site_read(&self, workspace_id: Uuid, read: Option<&SiteRead>) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "read": read });
        self.store.run(SAVE_SITE_READ, vars).await
    }

    async fn add_ad_search(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.run(ADD_AD_SEARCH, vars).await
    }

    async fn save_voice(&self, workspace_id: Uuid, voice: &SavedVoice) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "voice": voice });
        self.store.run(SAVE_VOICE, vars).await
    }

    async fn list_hidden_ads(&self, workspace_id: Uuid) -> Result<Vec<HiddenAd>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_HIDDEN, vars).await
    }

    async fn save_hidden_ad(&self, workspace_id: Uuid, ad: &HiddenAd) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "ad": ad });
        self.store.run(SAVE_HIDDEN, vars).await
    }

    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_NAMES, vars).await
    }

    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let key = format_name_key(name);
        let vars = json!({ "workspace_id": workspace_id, "key": key, "name": name });
        self.store.run(SAVE_NAME, vars).await
    }

    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "key": format_name_key(name) });
        self.store.run(DELETE_NAME, vars).await
    }
}
