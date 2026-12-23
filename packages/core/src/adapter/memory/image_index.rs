use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use super::marketing_repo::MemoryMarketingRepository;
use crate::domain::media::{ImageOwner, ImageTarget};
use crate::domain::media_port::ImageIndex;
use crate::domain::port::Result;

fn build_target(kind: ImageOwner, id: Uuid, image_url: Option<&String>) -> Option<ImageTarget> {
    let image_url = image_url.filter(|url| url.starts_with("http"))?.clone();
    Some(ImageTarget {
        kind,
        id,
        image_url,
    })
}

#[async_trait]
impl ImageIndex for MemoryMarketingRepository {
    async fn list_unsaved_images(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<ImageTarget>> {
        let ads = lock(&self.ads);
        let products = lock(&self.products);
        let ad_targets = ads
            .iter()
            .filter(|row| row.tenant_id == tenant_id && row.image_key.is_none())
            .filter_map(|row| build_target(ImageOwner::Ad, row.id, row.details.image_url.as_ref()));
        let product_targets = products
            .iter()
            .filter(|row| row.tenant_id == tenant_id && row.image_key.is_none())
            .filter_map(|row| {
                build_target(ImageOwner::Product, row.id, row.details.image_url.as_ref())
            });
        let limit = usize::try_from(limit).unwrap_or_default();
        Ok(ad_targets.chain(product_targets).take(limit).collect())
    }

    async fn save_image_key(&self, target: &ImageTarget, key: &str) -> Result<()> {
        let key = Some(key.to_string());
        match target.kind {
            ImageOwner::Ad => lock(&self.ads)
                .iter_mut()
                .filter(|row| row.id == target.id)
                .for_each(|row| row.image_key.clone_from(&key)),
            ImageOwner::Product => lock(&self.products)
                .iter_mut()
                .filter(|row| row.id == target.id)
                .for_each(|row| row.image_key.clone_from(&key)),
        }
        Ok(())
    }
}
