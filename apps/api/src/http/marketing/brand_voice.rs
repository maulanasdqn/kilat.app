use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use kilat_core::domain::brand_site::SiteProfile;
use kilat_core::domain::brand_voice::{BrandReader, BrandVoice, SavedVoice};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media_port::PictureSource;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::source_search::format_month;
use kilat_core::domain::source_switch::SourceSwitch;
use uuid::Uuid;

use crate::http::AppState;

const READ_TIMEOUT: Duration = Duration::from_secs(15);

pub struct BrandState {
    pub reader: Option<Arc<dyn BrandReader>>,
    pub searches: Arc<dyn SearchRepository>,
    pub switch: SourceSwitch,
    pub monthly_reads: i64,
    pub site_pictures: Arc<dyn PictureSource>,
}

async fn fetch_voice(
    state: &AppState,
    workspace_id: Uuid,
    site_text: &str,
) -> Result<Option<BrandVoice>, DomainError> {
    let brand_state = &state.marketing.brand_state;
    let Some(reader) = &brand_state.reader else {
        return Ok(None);
    };
    let month = format_month(Utc::now());
    let limit = brand_state.monthly_reads;
    if site_text.trim().is_empty() || !brand_state.searches.try_take_slot(&month, limit).await? {
        return Ok(None);
    }
    let answer =
        tokio::time::timeout(READ_TIMEOUT, reader.read_voice(workspace_id, site_text)).await;
    let late = |_| DomainError::Upstream("The brand read took too long.".to_string());
    answer.map_err(late)?.map(Some)
}

async fn find_voice(
    state: &AppState,
    workspace_id: Uuid,
    (website, site): (&str, &SiteProfile),
) -> Result<BrandVoice, DomainError> {
    let brands = &state.marketing.brands;
    let saved = brands.find_brand(workspace_id).await?.voice;
    if let Some(saved) = saved.filter(|saved| saved.website == website) {
        return Ok(saved.voice);
    }
    let Some(voice) = fetch_voice(state, workspace_id, &site.build_public_text()).await? else {
        return Ok(BrandVoice::default());
    };
    let saved = SavedVoice {
        website: website.to_string(),
        voice,
    };
    brands.save_voice(workspace_id, &saved).await?;
    Ok(saved.voice)
}

pub async fn load_voice(
    state: &AppState,
    workspace_id: Uuid,
    source: (&str, &SiteProfile),
) -> BrandVoice {
    let found = find_voice(state, workspace_id, source).await;
    found.unwrap_or_else(|error| {
        tracing::warn!(%workspace_id, %error, "The brand read failed. The setup continues.");
        BrandVoice::default()
    })
}
