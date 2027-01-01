use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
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

#[derive(Default)]
pub struct MemoryBrandRepository {
    brands: Mutex<HashMap<Uuid, BrandProfile>>,
    hidden: Mutex<BTreeMap<(Uuid, Uuid), HiddenAd>>,
    follows: Mutex<BTreeMap<(Uuid, String), String>>,
    wishes: Mutex<BTreeSet<(Uuid, String)>>,
}

#[async_trait]
impl BrandRepository for MemoryBrandRepository {
    async fn find_brand(&self, workspace_id: Uuid) -> Result<BrandProfile> {
        let brands = lock(&self.brands);
        Ok(brands.get(&workspace_id).cloned().unwrap_or_default())
    }

    async fn save_countries(&self, workspace_id: Uuid, countries: &[String]) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().countries = countries.to_vec();
        Ok(())
    }

    async fn save_ship_countries(&self, workspace_id: Uuid, codes: &[String]) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().ship_countries = codes.to_vec();
        Ok(())
    }

    async fn save_details(&self, workspace_id: Uuid, details: &BrandDetails) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().details = details.clone();
        Ok(())
    }

    async fn save_writing(&self, workspace_id: Uuid, writing: &BrandWriting) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().writing = Some(writing.clone());
        Ok(())
    }

    async fn add_site_read(&self, workspace_id: Uuid) -> Result<()> {
        lock(&self.brands)
            .entry(workspace_id)
            .or_default()
            .site_reads += 1;
        Ok(())
    }

    async fn save_site_read(&self, workspace_id: Uuid, read: Option<&SiteRead>) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().site_read = read.cloned();
        Ok(())
    }

    async fn add_ad_search(&self, workspace_id: Uuid) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().ad_searches += 1;
        Ok(())
    }

    async fn save_voice(&self, workspace_id: Uuid, voice: &SavedVoice) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().voice = Some(voice.clone());
        Ok(())
    }

    async fn save_subject(&self, workspace_id: Uuid, words: &SubjectWords) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().subject.words = words.clone();
        Ok(())
    }

    async fn save_site_pictures(&self, workspace_id: Uuid, rows: &[PostPicture]) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands
            .entry(workspace_id)
            .or_default()
            .subject
            .site_pictures = rows.to_vec();
        Ok(())
    }

    async fn save_subject_picture(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        let mut brands = lock(&self.brands);
        let pictures = &mut brands.entry(workspace_id).or_default().subject.pictures;
        pictures.retain(|known| known != key);
        pictures.insert(0, key.to_string());
        pictures.truncate(MAX_SUBJECT_PICTURES);
        Ok(())
    }

    async fn list_hidden_ads(&self, workspace_id: Uuid) -> Result<Vec<HiddenAd>> {
        let hidden = lock(&self.hidden);
        let mine = hidden.iter().filter(|(key, _)| key.0 == workspace_id);
        Ok(mine.map(|(_, ad)| ad.clone()).collect())
    }

    async fn save_hidden_ad(&self, workspace_id: Uuid, ad: &HiddenAd) -> Result<()> {
        lock(&self.hidden).insert((workspace_id, ad.ad_id), ad.clone());
        Ok(())
    }

    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let follows = lock(&self.follows);
        let mine = follows.iter().filter(|(key, _)| key.0 == workspace_id);
        Ok(mine.map(|(_, name)| name.clone()).collect())
    }

    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        lock(&self.follows).insert((workspace_id, format_name_key(name)), name.to_string());
        Ok(())
    }

    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        lock(&self.follows).remove(&(workspace_id, format_name_key(name)));
        Ok(())
    }

    async fn list_all_wishes(&self, _since: DateTime<Utc>) -> Result<Vec<String>> {
        let domains: BTreeSet<String> =
            lock(&self.wishes).iter().map(|row| row.1.clone()).collect();
        Ok(domains.into_iter().collect())
    }

    async fn list_wishes(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let wishes = lock(&self.wishes);
        let mine = wishes.iter().filter(|row| row.0 == workspace_id);
        Ok(mine.map(|row| row.1.clone()).collect())
    }

    async fn save_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()> {
        lock(&self.wishes).insert((workspace_id, domain.to_string()));
        Ok(())
    }

    async fn delete_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()> {
        lock(&self.wishes).remove(&(workspace_id, domain.to_string()));
        Ok(())
    }

    async fn save_time_zone(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().time_zone = Some(name.to_string());
        Ok(())
    }

    async fn save_yes_rule(&self, workspace_id: Uuid, rule: YesRule) -> Result<()> {
        let mut brands = lock(&self.brands);
        brands.entry(workspace_id).or_default().yes_rule = rule;
        Ok(())
    }

    async fn save_visit(&self, workspace_id: Uuid) -> Result<()> {
        if let Some(brand) = lock(&self.brands).get_mut(&workspace_id) {
            brand.opened_at = Some(Utc::now());
        }
        Ok(())
    }

    async fn find_watched(&self, workspace_id: Uuid) -> Result<WatchedBrand> {
        let profile = self.find_brand(workspace_id).await?;
        let follows = self.list_followed_names(workspace_id).await?;
        Ok(WatchedBrand::build(&profile, follows))
    }

    async fn list_watched(&self, since: DateTime<Utc>) -> Result<Vec<WatchedBrand>> {
        let brands = lock(&self.brands).clone();
        let is_awake = |brand: &BrandProfile| brand.opened_at.is_none_or(|opened| opened > since);
        let mut watched = Vec::new();
        for (id, _) in brands.iter().filter(|(_, brand)| is_awake(brand)) {
            watched.push(self.find_watched(*id).await?);
        }
        Ok(watched)
    }
}
