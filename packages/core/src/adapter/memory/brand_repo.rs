use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::brand_profile::{BrandProfile, BrandRepository};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryBrandRepository {
    brands: Mutex<HashMap<Uuid, BrandProfile>>,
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
}
