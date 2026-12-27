pub mod ad_explorer;
pub mod ads;
pub mod advertisers;
pub mod ask_letters;
pub mod batch_view;
pub mod batch_writer;

pub mod billing;
pub mod blog;
pub mod blog_state;
mod blog_words;
pub mod board_doc;
pub mod boards;
pub mod bookmark_save;
pub mod bookmarks;
pub mod brand;
pub mod brand_ads;
pub mod brand_daily;
pub mod brand_follows;
pub mod brand_rivals;
pub mod brand_search;
pub mod brand_setup;
pub mod brand_voice;
pub mod brand_week;
pub mod byte_range;
pub mod card_files;
pub mod carousel_cards;
mod carousel_routes;
pub mod carousels;
pub mod collect;
pub mod credits;
mod csv_rows;
mod due_letters;
mod due_phones;
pub mod export;
mod file_answer;
pub mod folders;
pub mod follow_wishes;
mod idea_wait;
pub mod late_bills;
pub mod late_days;
mod late_letters;
pub mod media;
pub mod move_page;
pub mod moved_files;
mod next_post;
pub mod own_items;
pub mod own_work;
mod payer;
mod place_words;
pub mod plan_asks;
pub mod plan_end;
pub mod plan_offers;
pub mod plan_routes;
pub mod plan_turns;
pub mod post_allowance;
pub mod post_batches;
mod post_checks;
pub mod post_claims;
pub mod post_create;
pub mod post_delivery;
pub mod post_doc;
pub mod post_edits;
pub mod post_groups;
pub mod post_letters;
pub mod post_link;
pub mod post_pictures;
pub mod post_plans;
pub mod post_prices;
pub mod post_products;
pub mod post_review;
mod post_routes;
pub mod post_setup;
pub mod post_source;
pub mod post_subject;
pub mod post_videos;
pub mod post_waiting;
pub mod post_week;
pub mod posted_days;
pub mod posts;
pub mod product_choices;
pub mod product_links;
pub mod product_page;
pub mod product_wait;
pub mod products;
pub mod questions;
mod result_answers;
mod results;
pub mod rival_page;
mod routes;
pub mod search;
pub mod searches;
pub mod shared;
pub mod shared_answers;
pub mod shop_tracking;
pub mod shops;
pub mod site_reader;
pub mod source_start;
pub mod trial_mails;
mod trial_moment;
pub mod video_files;
pub mod video_looks;
pub mod video_news;
mod video_routes;
pub mod video_state;
pub mod video_words;
pub mod videos;
pub mod waiting_shops;
pub mod week_mails;
pub mod weekly;
pub mod word_view;
pub mod work_files;
pub mod write_stop;

pub use routes::build_routes;

use std::sync::Arc;

use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::application::small_pictures::SmallPictures;
use kilat_core::domain::brand_profile::BrandRepository;
use kilat_core::domain::country::validate_countries;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing_port::{
    MarketingRepository, TechniqueAnalysis, VideoQueue, VideoRepository,
};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::shop_port::ShopRepository;
use serde::Deserialize;
use uuid::Uuid;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;
const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PER_PAGE: i64 = 25;
const MAX_PER_PAGE: i64 = 100;

pub struct MarketingState {
    pub repository: Arc<dyn MarketingRepository>,
    pub shops: Arc<dyn ShopRepository>,
    pub boards: boards::BoardState,
    pub brands: Arc<dyn BrandRepository>,
    pub brand_state: brand_voice::BrandState,
    pub videos: Arc<dyn VideoRepository>,
    pub video_queue: Arc<dyn VideoQueue>,
    pub analysis: Option<Arc<dyn TechniqueAnalysis>>,
    pub media: Arc<dyn MediaStore>,
    pub images: Arc<ImageMirror>,
    pub pictures: Arc<SmallPictures>,
    pub posts: post_setup::PostSetup,
    pub post_videos: post_videos::VideoSetup,
    pub blog: blog_state::BlogState,
    pub credits: Option<credits::CreditSetup>,
    pub questions: questions::QuestionSetup,
    pub daily_video_limit: i64,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ListQuery {
    pub limit: Option<i64>,
}

impl ListQuery {
    fn row_limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct PageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub source: Option<String>,
    pub q: Option<String>,
}

fn find_trimmed_text(value: Option<&String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn read_countries(value: Option<&String>) -> Result<Vec<String>, DomainError> {
    let text = find_trimmed_text(value).unwrap_or_default();
    validate_countries(text.split(',').filter(|code| !code.trim().is_empty()))
}

impl PageQuery {
    fn build_source(source: Option<String>) -> Self {
        Self {
            page: None,
            per_page: None,
            source,
            q: None,
        }
    }

    pub(super) fn to_filter(&self) -> ListFilter {
        ListFilter {
            source: find_trimmed_text(self.source.as_ref()),
            search: find_trimmed_text(self.q.as_ref()),
            page: self.page.unwrap_or(DEFAULT_PAGE).max(DEFAULT_PAGE),
            per_page: self
                .per_page
                .unwrap_or(DEFAULT_PER_PAGE)
                .clamp(1, MAX_PER_PAGE),
        }
    }
}

pub(crate) fn build_missing_error(entity: &str, id: Uuid) -> DomainError {
    DomainError::NotFound(format!("kilat does not have the {entity} {id}"))
}
