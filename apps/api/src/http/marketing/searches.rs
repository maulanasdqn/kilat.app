use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::search_wait::SearchWait;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::{PERSON_PRIORITY, SEARCH_TRIES};

use super::source_start::{is_source_open, start_source, SearchStart};
use super::word_view::{load_word, Word, WordQuery, WordView};
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const DAILY_WORDS: i64 = 20;
const RECENT_WORDS: i64 = 3;
const TOO_MANY_WORDS: &str = "You looked for 20 new words today. Look for more tomorrow.";

async fn start_word(state: &AppState, reader: ShopReader, word: &Word) -> Result<(), DomainError> {
    let searches = &state.marketing.brand_state.searches;
    let catalog_id = reader.catalog_id;
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: SEARCH_TRIES,
    };
    let mut requests = Vec::new();
    for request in word.build_requests() {
        let topic = request.build_topic();
        if !is_source_open(state, &topic.source) {
            continue;
        }
        let found = searches.find_search(catalog_id, &topic).await?;
        if found.is_none_or(|search| search.is_open(Utc::now(), start.priority)) {
            requests.push(request);
        }
    }
    if requests.is_empty() {
        return Ok(());
    }
    let day = format!("{}:{}", reader.workspace_id, Utc::now().date_naive());
    if !searches.try_take_slot(&day, DAILY_WORDS).await? {
        return Err(DomainError::QuotaExceeded(TOO_MANY_WORDS.to_string()));
    }
    for request in &requests {
        start_source(state, catalog_id, (request, start)).await?;
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/searches", tag = "Marketing", security(("api_key" = [])),
    request_body = WordQuery, responses((status = 200, body = WordView,
        description = "The search with its state. A search that runs starts one time"),
        (status = 402, description = "The workspace looked for 20 new words today")))]
pub async fn start_word_search(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(query): ValidJson<WordQuery>,
) -> ApiResult<Json<WordView>> {
    let reader = member.build_reader()?;
    let word = query.read()?;
    start_word(&state, reader, &word).await?;
    let visit = word.build_visit();
    let searches = &state.marketing.brand_state.searches;
    searches.save_visit(reader.workspace_id, &visit).await?;
    let view = load_word(&state, reader.catalog_id, &word).await?;
    if let Some(person_id) = member.person_id.filter(|_| view.is_open()) {
        let wait = SearchWait {
            catalog_id: reader.catalog_id,
            workspace_id: reader.workspace_id,
            person_id,
            word: visit.word,
            country: visit.country,
            asked_at: Utc::now(),
        };
        searches.save_wait(&wait).await?;
    }
    Ok(Json(view))
}

#[utoipa::path(get, path = "/api/v1/searches", tag = "Marketing", security(("api_key" = [])),
    params(WordQuery), responses((status = 200, body = WordView)))]
pub async fn find_word_search(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<WordQuery>,
) -> ApiResult<Json<WordView>> {
    let word = query.read()?;
    let view = load_word(&state, reader.catalog_id(), &word).await?;
    if !view.is_open() {
        let searches = &state.marketing.brand_state.searches;
        let owner = reader.0.workspace_id;
        searches.try_take_wait(owner, &word.build_visit()).await?;
    }
    Ok(Json(view))
}

#[utoipa::path(get, path = "/api/v1/searches/recent", tag = "Marketing",
    security(("api_key" = [])), responses((status = 200, body = Vec<WordView>)))]
pub async fn list_recent_searches(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<WordView>>> {
    let searches = &state.marketing.brand_state.searches;
    let visits = searches.list_visits(reader.0.workspace_id, RECENT_WORDS);
    let mut views = Vec::new();
    for visit in visits.await? {
        let query = WordQuery {
            word: visit.word,
            country: visit.country,
        };
        let word = query.read()?;
        views.push(load_word(&state, reader.catalog_id(), &word).await?);
    }
    Ok(Json(views))
}
