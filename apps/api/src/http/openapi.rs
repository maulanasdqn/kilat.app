use serde::Serialize;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::pagination::PageMetaDoc;
pub use super::pagination::PaginatedAdvertisers;
use kilat_core::domain::entity::Job;

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedJobs {
    pub data: Vec<Job>,
    pub meta: PageMetaDoc,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedProducts {
    pub data: Vec<kilat_core::domain::marketing::Product>,
    pub meta: PageMetaDoc,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedAds {
    pub data: Vec<kilat_core::domain::marketing::Ad>,
    pub meta: PageMetaDoc,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedShops {
    pub data: Vec<kilat_core::domain::shop_list::ShopSummary>,
    pub meta: PageMetaDoc,
}

use super::marketing::board_doc::BoardDoc;
use super::marketing::plan_routes::PlanDoc;
use super::marketing::post_doc::PostDoc;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "kilat.app API",
        version = "0.1.0",
        description = "Scraping, marketing analysis, and video API"
    ),
    paths(
        super::health::get_health,
        super::health::get_readiness,
        super::jobs_extra::scrape_simple,
        super::jobs::create_job,
        super::jobs::list_jobs,
        super::jobs::get_job,
        super::jobs::cancel_job,
        super::jobs_extra::create_batch,
        super::jobs_extra::retry_job,
        super::jobs_extra::update_priority,
        super::scrape_sync::scrape_sync,
        super::results::get_result,
        super::results::get_screenshot,
        super::usage::get_usage,
        super::crawl::create_crawl,
        super::marketing::products::import_products,
        super::marketing::products::import_product_csv,
        super::marketing::products::list_products,
        super::marketing::products::list_currencies,
        super::marketing::product_page::find_product,
        super::marketing::products::list_history,
        super::marketing::shops::list_niches,
        super::marketing::shops::list_shops,
        super::marketing::shops::get_shop,
        super::marketing::shops::list_shop_history, super::marketing::shops::figures::get_shop_figures, super::marketing::shops::tiktok::get_shop_tiktok,
        super::marketing::shops::list_shop_products,
        super::marketing::shop_tracking::create_shop_tracked,
        super::marketing::shop_tracking::save_shop_tracked,
        super::marketing::shop_tracking::delete_shop_tracked,
        super::marketing::shop_tracking::list_tracked_domains,
        super::marketing::waiting_shops::list_waiting_shops,
        super::marketing::waiting_shops::delete_waiting_shop,
        super::marketing::export::export_shops,
        super::marketing::export::export_ads,
        super::marketing::export::export_advertisers,
        super::marketing::export::export_products,
        super::marketing::search::find_matches,
        super::marketing::media::get_media,
        super::marketing::media::save_images,
        super::marketing::ads::import_ads,
        super::marketing::ads::import_ad_csv,
        super::marketing::brand::list_countries,
        super::marketing::brand::find_brand,
        super::marketing::brand::save_brand_countries,
        super::marketing::brand::save_brand_language,
        super::marketing::brand::save_brand,
        super::marketing::brand::list_languages,
        super::marketing::brand_search::find_brand_search,
        super::marketing::brand_setup::read_brand_site,
        super::marketing::brand_setup::start_told_brand,
        super::marketing::brand_ads::list_brand_ads,
        super::marketing::brand_week::find_brand_week,
        super::marketing::rival_page::find_rival_page,
        super::marketing::brand_rivals::list_rivals,
        super::marketing::brand_ads::list_type_names,
        super::marketing::brand_ads::hide_brand_ad,
        super::marketing::brand_follows::list_followed_brands,
        super::marketing::brand_follows::save_followed_brand,
        super::marketing::brand_follows::delete_followed_brand,
        super::marketing::ad_explorer::list_ads,
        super::marketing::ad_explorer::find_ad,
        super::marketing::ad_explorer::list_ad_versions,
        super::marketing::advertisers::list_advertisers,
        super::marketing::ads::create_technique,
        super::marketing::ads::list_techniques,
        super::marketing::videos::create_video,
        super::marketing::videos::list_videos,
        super::marketing::videos::get_video,
        super::marketing::videos::get_video_file,
        super::marketing::collect::create_collection,
        super::marketing::collect::find_collection,
        super::marketing::collect::retry_failed,
        super::marketing::brand_daily::start_daily_part,
        super::marketing::searches::start_word_search,
        super::marketing::searches::find_word_search,
        super::marketing::searches::list_recent_searches,
        super::marketing::questions::list_questions,
        super::marketing::questions::get_question,
        super::marketing::questions::own::start_own_look,
        super::marketing::questions::own::hide_question,
        super::marketing::questions::own::show_question,
        super::marketing::questions::visits::count_waiting_questions,
    ),
    components(schemas(
        kilat_core::domain::entity::Tenant,
        kilat_core::domain::entity::TenantPlan,
        kilat_core::domain::entity::Job,
        kilat_core::domain::entity::ScrapeJobRequest,
        kilat_core::domain::entity::ScrapeJobResult,
        kilat_core::domain::entity::WorkflowStep,
        kilat_core::domain::entity::ProxyStrategy,
        kilat_core::domain::entity::ProfileStrategy,
        kilat_core::domain::entity::UsageRecord,
        kilat_core::domain::entity_ext::CrawlRequest,
        kilat_core::domain::entity_ext::CrawlResponse,
        kilat_core::domain::job_status::JobStatus,
        super::jobs::CreateJobRequest,
        super::jobs_extra::SimpleScrapeRequest,
        super::jobs_extra::SimpleScrapeResponse,
        super::jobs_extra::BatchRequest,
        super::jobs_extra::BatchResponse,
        super::jobs_extra::UpdatePriorityRequest,
        super::usage::UsageSummary,
        super::marketing::collect::CollectBody,
        super::marketing::collect::CollectView,
        super::marketing::collect::AgainView,
        super::marketing::word_view::WordView,
        kilat_sources::collect::CollectRequest,
        kilat_sources::collect::CollectSource,
        kilat_core::domain::shop::Shop,
        kilat_core::domain::shop::ShopDraft,
        PaginatedJobs,
        PaginatedProducts,
        PaginatedAds,
        PaginatedShops,
        PaginatedAdvertisers,
        kilat_core::domain::ad_list::Advertiser,
        kilat_core::domain::ad_list::AdSort,
        kilat_core::domain::ad_list::AdMedia,
        kilat_core::domain::ad_list::AdvertiserSort,
        kilat_core::domain::shop::ShopSnapshot,
        kilat_core::domain::shop_list::ShopSummary,
        kilat_core::domain::shop_list::ProductCard,
        kilat_core::domain::shop_list::ShopSort,
        kilat_core::domain::shop_list::ShopProductSort,
        super::pagination::PageMetaDoc,
        super::health::ReadinessResponse,
        super::health::ReadinessChecks,
        super::health::CheckResult,
    )),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Jobs", description = "Scrape job management"),
        (name = "Results", description = "Job result retrieval"),
        (name = "Crawl", description = "Multi-page crawl"),
        (name = "Usage", description = "Usage tracking"),
        (name = "Marketing", description = "Products, ads, techniques, and videos"),
        (name = "Media", description = "Stored images and the image copy"),
        (name = "Brand", description = "The brand of a workspace and the countries of its buyers"),
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    #[rustfmt::skip]
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) { // ste-ignore: C1.6
        openapi.merge(BoardDoc::openapi());
        openapi.merge(PostDoc::openapi());
        openapi.merge(PlanDoc::openapi());
        openapi.merge(super::account_doc::AccountDoc::openapi());
        openapi.merge(super::own_brands::OwnBrandDoc::openapi());
        openapi.merge(super::team::TeamDoc::openapi().merge_from(super::discord::DiscordDoc::openapi()).merge_from(super::projects::ProjectDoc::openapi()).merge_from(super::projects::emails::sent::EmailDoc::openapi()).merge_from(super::projects::companies::CompanyDoc::openapi()));
        openapi.merge(super::own_files::OwnFileDoc::openapi());
        openapi.merge(super::marketing::post_review::links::YesLinkDoc::openapi());
        // ste-ignore: C1.6
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "api_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-Api-Key"))),
        );
    }
}
