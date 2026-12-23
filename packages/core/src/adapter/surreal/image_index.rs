use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::marketing_repo::SurrealMarketingRepository;
use crate::domain::media::{ImageOwner, ImageTarget};
use crate::domain::media_port::ImageIndex;
use crate::domain::port::Result;

fn build_list_query(kind: ImageOwner) -> String {
    let table = kind.table();
    let label = match kind {
        ImageOwner::Ad => "ad",
        ImageOwner::Product => "product",
    };
    format!(
        "SELECT record::id(id) AS id, image_url, '{label}' AS kind FROM {table} \
         WHERE tenant_id = $tenant_id AND image_key = NONE \
         AND string::starts_with(image_url ?? '', 'http') LIMIT $limit"
    )
}

#[async_trait]
impl ImageIndex for SurrealMarketingRepository {
    async fn list_unsaved_images(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<ImageTarget>> {
        let vars = json!({ "tenant_id": tenant_id, "limit": limit });
        let store = self.store();
        let mut targets: Vec<ImageTarget> = store
            .load_rows(&build_list_query(ImageOwner::Ad), vars.clone())
            .await?;
        let room = limit - i64::try_from(targets.len()).unwrap_or(limit);
        if room > 0 {
            let vars = json!({ "tenant_id": tenant_id, "limit": room });
            let products = store
                .load_rows(&build_list_query(ImageOwner::Product), vars)
                .await?;
            targets.extend(products);
        }
        Ok(targets)
    }

    async fn save_image_key(&self, target: &ImageTarget, key: &str) -> Result<()> {
        let query = format!(
            "UPDATE type::record('{}', <uuid>$id) SET image_key = $key RETURN NONE",
            target.kind.table()
        );
        self.store()
            .run(&query, json!({ "id": target.id, "key": key }))
            .await
    }
}
