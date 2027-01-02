use chrono::{DateTime, Utc};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::country::{find_country, validate_countries, Country};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::search_words::list_search_words;
use kilat_core::domain::source_search::{
    build_search_word, SearchState, SearchVisit, SourceSearch,
};
use kilat_core::domain::wider_words::build_wider_words;
use kilat_sources::collect::{CollectRequest, CollectSource};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::source_start::is_source_open;
use crate::add_request_schema;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

#[path = "word_source.rs"]
mod word_source;

use word_source::merge_sources;

const EMPTY_WORD: &str = "Write a word, such as coffee grinder.";
const EMPTY_COUNTRY: &str = "Choose a country. Send a code of 2 letters, for example US.";

#[derive(Debug, Deserialize, utoipa::ToSchema, utoipa::IntoParams, ZodSchema)]
pub struct WordQuery {
    #[zod(max_length(500))]
    pub word: String,
    #[zod(max_length(500))]
    pub country: String,
}

add_request_schema!(WordQuery);

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SourceView {
    pub source: String,
    pub state: SearchState,
    pub ad_count: i64,
    pub next_try_at: Option<DateTime<Utc>>,
    pub has_next_day: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct WordCount {
    pub word: String,
    pub ad_count: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct WordView {
    pub word: String,
    pub country: Country,
    pub countries: Vec<Country>,
    pub ad_count: i64,
    pub sources: Vec<SourceView>,
    pub wider: Vec<WordCount>,
}

pub struct Word {
    pub text: String,
    pub countries: Vec<Country>,
}

impl WordView {
    pub fn is_open(&self) -> bool {
        self.sources.iter().any(|view| {
            view.has_next_day || matches!(view.state, SearchState::Running | SearchState::Waiting)
        })
    }

    pub fn is_ready(&self) -> bool {
        let mut views = self.sources.iter();
        views.any(|view| matches!(view.state, SearchState::Found | SearchState::Empty))
    }
}

impl WordQuery {
    pub fn read(&self) -> Result<Word, DomainError> {
        let text = build_search_word(&self.word);
        if text.is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_WORD.to_string()));
        }
        let codes = self.country.split(',').map(str::trim);
        let codes = validate_countries(codes.filter(|code| !code.is_empty()))?;
        let countries: Vec<Country> = codes.iter().filter_map(|code| find_country(code)).collect();
        if countries.is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_COUNTRY.to_string()));
        }
        Ok(Word { text, countries })
    }
}

impl Word {
    pub fn build_visit(&self) -> SearchVisit {
        SearchVisit {
            word: self.text.clone(),
            country: self.list_codes().join(","),
        }
    }

    pub fn list_codes(&self) -> Vec<String> {
        let codes = self.countries.iter();
        codes.map(|country| country.code.to_string()).collect()
    }

    pub fn build_requests(&self) -> Vec<CollectRequest> {
        let countries = self.countries.iter();
        let requests = countries.map(|country| self.build_country_requests(*country));
        requests.flatten().collect()
    }

    fn build_country_requests(&self, country: Country) -> Vec<CollectRequest> {
        let is_domain = self.text.contains('.') && !self.text.contains([' ', '/']);
        let google = is_domain.then_some(CollectSource::GoogleAds);
        let sources = [Some(CollectSource::MetaAds), google];
        let words = list_search_words(&self.text, country.code);
        let query = words.into_iter().next().unwrap_or_default();
        let build = |source| CollectRequest {
            source,
            query: query.clone(),
            country: Some(country.code.to_string()),
            is_name: false,
            is_full: false,
        };
        sources.into_iter().flatten().map(build).collect()
    }
}

async fn count_ads(
    state: &AppState,
    catalog_id: Uuid,
    (text, word, source): (&str, &Word, Option<&str>),
) -> Result<i64, DomainError> {
    let filter = AdFilter {
        countries: word.list_codes(),
        ..AdFilter::build_default(ListFilter {
            source: source.map(String::from),
            search: Some(text.to_string()),
            page: 1,
            per_page: 1,
        })
    };
    let repository = &state.marketing.repository;
    Ok(repository.list_ads(catalog_id, &filter).await?.total)
}

fn get_shown_state(found: Option<&SourceSearch>) -> SearchState {
    match found {
        Some(search) if search.state == SearchState::Running && !search.is_running(Utc::now()) => {
            SearchState::Failed
        }
        Some(search) => search.state,
        None => SearchState::Empty,
    }
}

async fn load_sources(
    state: &AppState,
    catalog_id: Uuid,
    word: &Word,
) -> Result<Vec<SourceView>, DomainError> {
    let searches = &state.marketing.brand_state.searches;
    let mut views = Vec::new();
    for request in word.build_requests() {
        let topic = request.build_topic();
        let found = searches.find_search(catalog_id, &topic).await?;
        let place = (word.text.as_str(), word, Some(topic.source.as_str()));
        let ad_count = count_ads(state, catalog_id, place).await?;
        let is_open = is_source_open(state, &topic.source);
        let found = found.filter(|_| is_open);
        views.push(SourceView {
            state: if is_open {
                get_shown_state(found.as_ref())
            } else {
                SearchState::Closed
            },
            next_try_at: found.as_ref().and_then(|search| search.next_try_at),
            has_next_day: found.as_ref().is_some_and(SourceSearch::has_next_day),
            source: topic.source,
            ad_count,
        });
    }
    Ok(merge_sources(views))
}

pub async fn load_word(state: &AppState, catalog_id: Uuid, word: &Word) -> ApiResult<WordView> {
    let sources = load_sources(state, catalog_id, word).await?;
    let all = (word.text.as_str(), word, None);
    let ad_count = count_ads(state, catalog_id, all).await?;
    let is_empty = sources.iter().all(|view| view.state == SearchState::Empty);
    let mut wider = Vec::new();
    if ad_count == 0 && is_empty {
        for text in build_wider_words(&word.text) {
            let ad_count = count_ads(state, catalog_id, (&text, word, None)).await?;
            wider.push(WordCount {
                word: text,
                ad_count,
            });
        }
        wider.retain(|row| row.ad_count > 0);
    }
    Ok(WordView {
        word: word.text.clone(),
        country: word.countries[0],
        countries: word.countries.clone(),
        ad_count,
        sources,
        wider,
    })
}
