use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::run_with_retries;
use super::SurrealStore;
use crate::domain::ad_fit::HiddenAd;
use crate::domain::brand_index::format_name_key;
use crate::domain::brand_profile::{BrandDetails, BrandProfile, BrandRepository};
use crate::domain::brand_subject::{SubjectWords, MAX_SUBJECT_PICTURES};
use crate::domain::brand_voice::SavedVoice;
use crate::domain::daily_search::WatchedBrand;
use crate::domain::port::Result;
use crate::domain::post_language::BrandWriting;
use crate::domain::post_picture::PostPicture;
use crate::domain::site_read::SiteRead;
use crate::domain::yes_rule::YesRule;

const FIND_BRAND: &str = "SELECT * OMIT id, created_at, updated_at \
    FROM type::record('brands', <string>$workspace_id)";
const SAVE_COUNTRIES: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    countries = $countries, created_at = created_at ?? time::now(), updated_at = time::now()";
const SAVE_SHIP_COUNTRIES: &str =
    "UPSERT type::record('brands', <string>$workspace_id) SET ship_countries = $codes";
const SAVE_DETAILS: &str = "UPSERT type::record('brands', <string>$workspace_id) \
    MERGE object::extend($details, { updated_at: time::now() }); \
    UPDATE type::record('brands', <string>$workspace_id) SET created_at = created_at ?? time::now()";
const SAVE_WRITING: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    writing = $writing, created_at = created_at ?? time::now()";
const ADD_SITE_READ: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    site_reads = (site_reads ?? 0) + 1, created_at = created_at ?? time::now()";
const SAVE_SITE_READ: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    site_read = $read, created_at = created_at ?? time::now()";
const ADD_AD_SEARCH: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    ad_searches = (ad_searches ?? 0) + 1, created_at = created_at ?? time::now()";
const SAVE_ZONE: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    time_zone = $name, created_at = created_at ?? time::now()";
const SAVE_YES_RULE: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    yes_rule = $rule, created_at = created_at ?? time::now()";
const SAVE_VOICE: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    voice = $voice, created_at = created_at ?? time::now()";
const SAVE_SUBJECT: &str = "UPSERT type::record('brands', <string>$workspace_id) \
    MERGE { subject: $words }";
const SAVE_PICTURE: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    subject.pictures = array::slice(array::distinct( \
        array::concat([$key], subject.pictures ?? [])), 0, $max), \
    created_at = created_at ?? time::now()";
const SAVE_SITE_PICTURES: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    subject.site_pictures = $rows, created_at = created_at ?? time::now()";
const LIST_HIDDEN: &str = "SELECT ad_id, brand, product_type, created_at FROM hidden_ads \
    WHERE workspace_id = $workspace_id ORDER BY created_at DESC LIMIT 500";
const SAVE_HIDDEN: &str = "UPSERT type::record('hidden_ads', [$workspace_id, $ad.ad_id]) SET \
    workspace_id = $workspace_id, ad_id = $ad.ad_id, brand = $ad.brand, \
    product_type = $ad.product_type, created_at = created_at ?? time::now()";
const LIST_NAMES: &str = "SELECT VALUE name FROM brand_follows WHERE workspace_id = $workspace_id";
const SAVE_NAME: &str = "UPSERT type::record('brand_follows', [$workspace_id, $key]) SET \
    workspace_id = $workspace_id, name = $name, created_at = created_at ?? time::now()";
const DELETE_NAME: &str = "DELETE type::record('brand_follows', [$workspace_id, $key])";

const LIST_WISHES: &str = "SELECT VALUE domain FROM follow_wishes \
    WHERE workspace_id = $workspace_id AND created_at > time::now() - 7d";
const LIST_ALL_WISHES: &str = "RETURN array::distinct( \
    (SELECT VALUE domain FROM follow_wishes WHERE created_at > time::now() - 7d \
        AND (type::record('brands', <string>workspace_id).opened_at ?? created_at) \
            > <datetime>$since))";
const SAVE_WISH: &str = "UPSERT type::record('follow_wishes', [$workspace_id, $domain]) SET \
    workspace_id = $workspace_id, domain = $domain, created_at = time::now()";
const DELETE_WISH: &str = "DELETE type::record('follow_wishes', [$workspace_id, $domain])";
const SAVE_VISIT: &str = "UPDATE type::record('brands', <string>$workspace_id) SET \
    opened_at = time::now() RETURN NONE";
const READ_WATCHED: &str = "SELECT countries ?? [] AS countries, \
    product_types ?? [] AS product_types, own_words ?? [] AS own_words, language, array::concat( \
        (SELECT VALUE name FROM brand_follows WHERE workspace_id = record::id($parent.id)), \
        (SELECT VALUE type::record('shops', <uuid>shop_id).name FROM shop_follows \
            WHERE tenant_id = record::id($parent.id)) \
    ).filter(|$name: any| $name != NONE) AS follows";
const AWAKE: &str = "(opened_at ?? updated_at ?? created_at) > <datetime>$since \
    AND !fn::is_closed(record::id(id))";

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

    async fn save_ship_countries(&self, workspace_id: Uuid, codes: &[String]) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "codes": codes });
        self.store.run(SAVE_SHIP_COUNTRIES, vars).await
    }

    async fn save_details(&self, workspace_id: Uuid, details: &BrandDetails) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "details": details });
        self.store.run(SAVE_DETAILS, vars).await
    }

    async fn save_writing(&self, workspace_id: Uuid, writing: &BrandWriting) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "writing": writing });
        run_with_retries(|| self.store.run(SAVE_WRITING, vars.clone())).await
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

    async fn save_subject(&self, workspace_id: Uuid, words: &SubjectWords) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "words": words });
        self.store.run(SAVE_SUBJECT, vars).await
    }

    async fn save_site_pictures(&self, workspace_id: Uuid, rows: &[PostPicture]) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "rows": rows });
        self.store.run(SAVE_SITE_PICTURES, vars).await
    }

    async fn save_subject_picture(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        let max = MAX_SUBJECT_PICTURES;
        let vars = json!({ "workspace_id": workspace_id, "key": key, "max": max });
        self.store.run(SAVE_PICTURE, vars).await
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

    async fn list_all_wishes(&self, since: DateTime<Utc>) -> Result<Vec<String>> {
        let vars = json!({ "since": since });
        self.store.load_rows(LIST_ALL_WISHES, vars).await
    }

    async fn list_wishes(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_WISHES, vars).await
    }

    async fn save_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "domain": domain });
        self.store.run(SAVE_WISH, vars).await
    }

    async fn delete_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "domain": domain });
        self.store.run(DELETE_WISH, vars).await
    }

    async fn save_time_zone(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "name": name });
        run_with_retries(|| self.store.run(SAVE_ZONE, vars.clone())).await
    }

    async fn save_yes_rule(&self, workspace_id: Uuid, rule: YesRule) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "rule": rule });
        run_with_retries(|| self.store.run(SAVE_YES_RULE, vars.clone())).await
    }

    async fn save_visit(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.run(SAVE_VISIT, vars).await
    }

    async fn find_watched(&self, workspace_id: Uuid) -> Result<WatchedBrand> {
        let query = format!("{READ_WATCHED} FROM type::record('brands', <string>$workspace_id)");
        let vars = json!({ "workspace_id": workspace_id });
        let found = self.store.find_row(&query, vars).await?;
        Ok(found.unwrap_or_default())
    }

    async fn list_watched(&self, since: DateTime<Utc>) -> Result<Vec<WatchedBrand>> {
        let query = format!("{READ_WATCHED} FROM brands WHERE {AWAKE}");
        self.store
            .load_rows(&query, json!({ "since": since }))
            .await
    }
}
