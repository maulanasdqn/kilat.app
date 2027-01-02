use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use kilat_api::http::marketing::blog_state::BlogState;
use kilat_api::http::marketing::boards::BoardState;
use kilat_api::http::marketing::brand_voice::BrandState;
use kilat_api::http::marketing::post_setup::PostSetup;
use kilat_api::http::marketing::post_videos::VideoSetup;
use kilat_api::http::marketing::questions::QuestionSetup;
use kilat_api::http::marketing::MarketingState;
use kilat_core::adapter::memory::{
    MemoryBrandRepository, MemoryFolderRepository, MemoryMarketingRepository, MemoryMediaStore,
    MemorySceneRepository, MemorySearchRepository, MemoryShopRepository, MemoryVideoQueue,
    MemoryVideoRepository,
};
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::application::small_pictures::SmallPictures;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, AdDraft, TechniqueDraft};
use kilat_core::domain::marketing_port::TechniqueAnalysis;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::media_port::PictureSource;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_port::ShopRepository;
use kilat_core::domain::source_switch::SourceSwitch;
use serde_json::json;
use uuid::Uuid;

pub struct MockAnalysis;

#[async_trait]
impl TechniqueAnalysis for MockAnalysis {
    async fn analyze_ad(&self, _: Uuid, ad: &Ad) -> Result<TechniqueDraft, DomainError> {
        Ok(TechniqueDraft {
            hook: ad.details.title.clone(),
            offer: "offer".into(),
            call_to_action: "buy".into(),
            format: "demo".into(),
            emotion: "joy".into(),
            summary: "summary".into(),
        })
    }
}

struct FakePictures;

#[async_trait]
impl PictureSource for FakePictures {
    fn can_read(&self, url: &str) -> bool {
        url.starts_with("https://")
    }

    async fn fetch_picture(&self, url: &str) -> Result<MediaObject, DomainError> {
        if url.contains("lost") {
            return Err(DomainError::Upstream("The picture is lost.".into()));
        }
        Ok(MediaObject {
            bytes: b"\x89PNG\r\n\x1a\nabcd".to_vec(),
            content_type: "text/plain".into(),
        })
    }
}

fn build_brand_state() -> BrandState {
    BrandState {
        reader: None,
        searches: Arc::new(MemorySearchRepository::default()),
        switch: SourceSwitch::default(),
        monthly_reads: 2,
        site_pictures: Arc::new(FakePictures),
    }
}

fn build_post_setup() -> PostSetup {
    PostSetup {
        service: None,
        monthly_total: 4,
        monthly_posts: 3,
        max_changes: 2,
        has_articles: true,
        email_price: Some(12),
        price_timeout: Duration::from_millis(250),
        batch_wait: Duration::from_millis(120),
    }
}

pub fn build_marketing_state() -> MarketingState {
    let repository = Arc::new(MemoryMarketingRepository::default());
    let scenes = Arc::new(MemorySceneRepository::default());
    let media: Arc<MemoryMediaStore> = Arc::new(MemoryMediaStore::default());
    MarketingState {
        repository: repository.clone(),
        shops: Arc::new(MemoryShopRepository::default()),
        brands: Arc::new(MemoryBrandRepository::default()),
        brand_state: build_brand_state(),
        boards: BoardState {
            link_timeout: Duration::from_millis(250),
            ..BoardState::build(&Arc::new(MemoryFolderRepository::default()), true)
        },
        videos: Arc::new(MemoryVideoRepository::default()),
        video_queue: Arc::new(MemoryVideoQueue::default()),
        analysis: Some(Arc::new(MockAnalysis)),
        media: media.clone(),
        pictures: Arc::new(SmallPictures::new(media.clone())),
        images: Arc::new(ImageMirror::new(media, repository)),
        posts: build_post_setup(),
        post_videos: VideoSetup {
            scenes: scenes.clone(),
            files: scenes,
            daily_files: 2,
            monthly_files: 3,
            is_open: true,
        },
        blog: BlogState::new(None),
        credits: None,
        questions: QuestionSetup::default(),
        daily_video_limit: 1,
    }
}

pub async fn save_catalog_ad(marketing: &MarketingState, tenant_id: Uuid) -> Ad {
    let draft: AdDraft = serde_json::from_value(json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": "Fresh beans",
        "brand": "Harbor Roast", "body": "Roasted on Monday",
    }))
    .unwrap();
    marketing
        .repository
        .save_ad(tenant_id, &draft)
        .await
        .unwrap()
}

pub async fn save_catalog_shop(
    shops: &Arc<dyn ShopRepository>,
    tenant_id: Uuid,
    (domain, name): (&str, &str),
) -> Shop {
    let row = json!({ "source": "shopify", "domain": domain, "name": name, "currency": "USD" });
    let draft: ShopDraft = serde_json::from_value(row).unwrap();
    shops.save_shop(tenant_id, &draft).await.unwrap()
}
