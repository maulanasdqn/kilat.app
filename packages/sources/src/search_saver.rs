use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::entity::{Job, ScrapeJobResult};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::port::{JobRowSaver, Result};
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::shop::ShopDraft;
use kilat_core::domain::shop_port::ShopRepository;
use kilat_core::domain::source_search::{SearchOutcome, SearchTopic};
use kilat_core::domain::tiktok_profile::TikTokProfile;
use uuid::Uuid;

use crate::collect::{parse_rows, CollectRequest, CollectedRows};
use crate::draft_check::{validate_ads, validate_products, MAX_IMPORT_ROWS};

const COPY_ROWS: i64 = 200;
const BLOCKED: &str = "The site blocked the page. Use a proxy, or try again later.";

pub struct SaverPorts {
    pub marketing: Arc<dyn MarketingRepository>,
    pub shops: Arc<dyn ShopRepository>,
    pub searches: Arc<dyn SearchRepository>,
    pub images: Arc<ImageMirror>,
}

pub struct SearchSaver {
    ports: SaverPorts,
}

impl SearchSaver {
    pub fn new(ports: SaverPorts) -> Self {
        Self { ports }
    }

    async fn save_products(&self, tenant_id: Uuid, drafts: &[ProductDraft]) -> Result<usize> {
        if drafts.is_empty() {
            return Ok(0);
        }
        validate_products(drafts)?;
        for draft in drafts {
            self.ports.marketing.save_product(tenant_id, draft).await?;
        }
        Ok(drafts.len())
    }

    async fn save_ads(
        &self,
        tenant_id: Uuid,
        (topic, drafts): (&SearchTopic, &[AdDraft]),
    ) -> Result<usize> {
        if drafts.is_empty() {
            return Ok(0);
        }
        validate_ads(drafts)?;
        let marketing = &self.ports.marketing;
        let mut ids = Vec::with_capacity(drafts.len());
        for draft in drafts {
            ids.push(marketing.save_ad(tenant_id, draft).await?.id);
        }
        marketing
            .save_found_word(tenant_id, &ids, &topic.word)
            .await?;
        Ok(ids.len())
    }

    async fn save_shop(
        &self,
        tenant_id: Uuid,
        (draft, products): (&ShopDraft, &[ProductDraft]),
    ) -> Result<SearchOutcome> {
        for part in products.chunks(MAX_IMPORT_ROWS) {
            validate_products(part)?;
        }
        let shops = &self.ports.shops;
        let shop = shops.save_shop(tenant_id, draft).await?;
        for product in products {
            shops.save_shop_product(&shop, product).await?;
        }
        shops.save_colors(&shop).await?;
        Ok(SearchOutcome::build_shop(shop.id, products.len()))
    }

    async fn save_meta_page(&self, handle: &str, page_id: Option<String>) -> Result<SearchOutcome> {
        let Some(page_id) = page_id else {
            return Ok(SearchOutcome::build_found(0));
        };
        self.ports.shops.save_meta_page(handle, &page_id).await?;
        tracing::info!(handle, page_id, "Found the Meta page of a shop.");
        Ok(SearchOutcome::build_found(1))
    }

    async fn save_tiktok_profile(
        &self,
        profile: Option<Box<TikTokProfile>>,
    ) -> Result<SearchOutcome> {
        let Some(profile) = profile else {
            return Ok(SearchOutcome::build_found(0));
        };
        self.ports.shops.save_tiktok_profile(&profile).await?;
        Ok(SearchOutcome::build_found(profile.videos.len().max(1)))
    }

    fn start_image_copy(&self, tenant_id: Uuid) {
        let images = self.ports.images.clone();
        tokio::spawn(async move {
            match images.save_images(tenant_id, COPY_ROWS).await {
                Ok(report) => tracing::info!(
                    saved = report.saved,
                    failed = report.failed,
                    "Saved collected images."
                ),
                Err(err) => tracing::warn!(error = %err, "Did not save collected images."),
            }
        });
    }
}

#[async_trait]
impl JobRowSaver for SearchSaver {
    async fn save_rows(&self, job: &Job, result: &ScrapeJobResult) -> Result<()> {
        let Some(search) = self.ports.searches.find_job_search(job.id).await? else {
            return Ok(());
        };
        if result.blocked {
            return Err(DomainError::Upstream(BLOCKED.to_string()));
        }
        let topic = &search.topic;
        let request = CollectRequest::build_from_topic(topic)?;
        let tenant_id = job.tenant_id;
        let outcome = match parse_rows(&request, &result.extracted)? {
            CollectedRows::Products(drafts) => {
                SearchOutcome::build_found(self.save_products(tenant_id, &drafts).await?)
            }
            CollectedRows::Ads(mut drafts) => {
                drafts.retain(|draft| topic.is_brand_match(draft.brand.as_deref()));
                SearchOutcome::build_found(self.save_ads(tenant_id, (topic, &drafts)).await?)
            }
            CollectedRows::Shop(draft, products) => {
                self.save_shop(tenant_id, (&draft, &products)).await?
            }
            CollectedRows::MetaPage(page_id) => self.save_meta_page(&topic.word, page_id).await?,
            CollectedRows::TiktokProfile(profile) => self.save_tiktok_profile(profile).await?,
            CollectedRows::OtherSite => SearchOutcome::build_found(0),
        };
        self.ports.searches.save_outcome(job.id, &outcome).await?;
        self.start_image_copy(tenant_id);
        Ok(())
    }

    async fn save_failure(&self, job: &Job, is_last: bool) -> Result<Option<Duration>> {
        let searches = &self.ports.searches;
        let Some(search) = searches.find_job_search(job.id).await? else {
            return Ok(None);
        };
        let now = Utc::now();
        let pause = search.topic.find_pause();
        let outcome = SearchOutcome::build_failed((!is_last).then_some(pause), now);
        searches.save_outcome(job.id, &outcome).await?;
        let pause = outcome.next_try_at.map(|next| next - now);
        Ok(pause.and_then(|pause| pause.to_std().ok()))
    }
}
