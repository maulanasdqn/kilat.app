use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use super::ad_list::{AdFilter, Advertiser, AdvertiserFilter};
use super::list_page::ItemPage;
use super::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use super::port::Result;
use super::product_list::ProductFilter;
use super::video::{RenderRequest, RenderState, Video, VideoScript, VideoTicket};

#[async_trait]
pub trait MarketingRepository: Send + Sync {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product>;
    async fn find_product(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Product>>;
    async fn find_ad_product(&self, ad: &Ad) -> Result<Option<Product>>;
    async fn list_products(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<ItemPage<Product>>;
    async fn list_currencies(&self, tenant_id: Uuid, filter: &ProductFilter)
        -> Result<Vec<String>>;
    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>>;
    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad>;
    async fn save_found_word(&self, tenant_id: Uuid, ids: &[Uuid], word: &str) -> Result<()>;
    async fn find_ad(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>>;
    async fn list_ads(&self, tenant_id: Uuid, filter: &AdFilter) -> Result<ItemPage<Ad>>;
    async fn find_ads(&self, tenant_id: Uuid, ids: &[Uuid]) -> Result<Vec<Ad>> {
        let mut ads = Vec::new();
        for id in ids {
            ads.extend(self.find_ad(tenant_id, *id).await?);
        }
        Ok(ads)
    }
    async fn list_versions(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<Ad>>;
    async fn list_advertisers(
        &self,
        tenant_id: Uuid,
        filter: &AdvertiserFilter,
    ) -> Result<ItemPage<Advertiser>>;
    async fn list_ad_types(&self, tenant_id: Uuid, countries: &[String]) -> Result<Vec<String>>;
    async fn create_technique(&self, ad: &Ad, draft: &TechniqueDraft) -> Result<Technique>;
    async fn find_technique(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Technique>>;
    async fn find_ad_technique(&self, tenant_id: Uuid, ad_id: Uuid) -> Result<Option<Technique>>;
    async fn list_techniques(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Technique>>;
}

#[async_trait]
pub trait VideoRepository: Send + Sync {
    async fn create(&self, product: &Product, technique: &Technique) -> Result<Video>;
    async fn find(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Video>>;
    async fn list(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Video>>;
    async fn count_last_day(&self, tenant_id: Uuid) -> Result<i64>;
    async fn claim(&self, ticket: &VideoTicket) -> Result<Option<Video>>;
    async fn load_pending_ids(&self) -> Result<Vec<Uuid>>;
    async fn save_script(&self, id: Uuid, script: &VideoScript) -> Result<()>;
    async fn save_render_task(&self, id: Uuid, task_id: &str) -> Result<()>;
    async fn set_completed(&self, id: Uuid, file_name: &str) -> Result<()>;
    async fn set_failed(&self, id: Uuid, error: &str) -> Result<()>;
}

#[async_trait]
pub trait VideoQueue: Send + Sync {
    async fn enqueue_video(&self, video_id: Uuid) -> Result<()>;
    async fn dequeue_video(&self, timeout: Duration) -> Result<Option<VideoTicket>>;
    async fn ack_video(&self, video_id: Uuid) -> Result<()>;
}

#[async_trait]
pub trait TechniqueAnalysis: Send + Sync {
    async fn analyze_ad(&self, workspace_id: Uuid, ad: &Ad) -> Result<TechniqueDraft>;
}

#[async_trait]
pub trait ScriptWriting: Send + Sync {
    async fn write_script(&self, product: &Product, technique: &Technique) -> Result<VideoScript>;
}

#[async_trait]
pub trait VideoRendering: Send + Sync {
    async fn submit(&self, request: &RenderRequest) -> Result<String>;
    async fn fetch_state(&self, task_id: &str) -> Result<RenderState>;
    async fn fetch_file(&self, video_url: &str) -> Result<Vec<u8>>;
}
