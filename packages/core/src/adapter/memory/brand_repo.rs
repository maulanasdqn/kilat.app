use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::brand_index::clean_name;
use crate::domain::brand_profile::{BrandProfile, BrandRepository};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryBrandRepository {
    brands: Mutex<HashMap<Uuid, BrandProfile>>,
    follows: Mutex<BTreeMap<(Uuid, String), String>>,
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
    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let follows = lock(&self.follows);
        let mine = follows.iter().filter(|(key, _)| key.0 == workspace_id);
        Ok(mine.map(|(_, name)| name.clone()).collect())
    }

    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        lock(&self.follows).insert((workspace_id, clean_name(name)), name.to_string());
        Ok(())
    }

    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()> {
        lock(&self.follows).remove(&(workspace_id, clean_name(name)));
        Ok(())
    }
}
