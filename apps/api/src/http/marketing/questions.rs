pub mod looks;
pub mod matches;
pub mod own;
pub mod topics;
pub mod visits;

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::application::question_service::QuestionService;
use kilat_core::domain::buyer_question::{sort_questions, BuyerQuestion, VideoAnswer};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::question_place::QuestionPlace;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use self::looks::start_first_looks;
use self::own::{load_own_looks, remove_hidden, OwnLook};
use self::topics::{has_all_words, list_wider_words, load_topic_views, TopicView, WiderWord};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

const QUESTIONS_CLOSED: &str = "kilat cannot look for questions yet.";
const QUESTION_MISSING: &str = "kilat does not have this question now.";
const MOST_QUESTIONS: usize = 60;

#[derive(Default)]
pub struct QuestionSetup {
    pub service: Option<Arc<QuestionService>>,
    pub daily_looks: i64,
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct QuestionQuery {
    pub search: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct QuestionPost {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct QuestionView {
    pub id: Uuid,
    pub text: String,
    pub word: String,
    pub country: String,
    pub asks: usize,
    pub places: Vec<QuestionPlace>,
    pub answer: Option<VideoAnswer>,
    pub post: Option<QuestionPost>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct QuestionList {
    pub topics: Vec<TopicView>,
    pub is_looking: bool,
    pub total: usize,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub wider: Vec<WiderWord>,
    pub own: Vec<OwnLook>,
    pub look_credits: Option<i64>,
    pub items: Vec<QuestionView>,
}

impl QuestionSetup {
    pub fn find_service(&self) -> Result<&Arc<QuestionService>, DomainError> {
        let service = self.service.as_ref();
        service.ok_or_else(|| DomainError::NotConfigured(QUESTIONS_CLOSED.to_string()))
    }
}

fn find_question_post(posts: &[Post], question: &BuyerQuestion) -> Option<QuestionPost> {
    let found = posts
        .iter()
        .filter(|post| post.state != PostState::Failed && question.is_post(post));
    let last = found.max_by_key(|post| post.created_at)?;
    Some(QuestionPost {
        id: last.id,
        created_at: last.created_at,
    })
}

fn build_view(question: BuyerQuestion, posts: &[Post]) -> QuestionView {
    QuestionView {
        id: question.id,
        asks: question.count_asks(),
        post: find_question_post(posts, &question),
        text: question.text,
        word: question.topic.word,
        country: question.topic.country,
        places: question.places,
        answer: question.answer,
    }
}

fn split_by_search(all: Vec<BuyerQuestion>, search: &str) -> (Vec<BuyerQuestion>, Vec<WiderWord>) {
    let (mut found, mut others): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|question| has_all_words(question, search));
    sort_questions(&mut found);
    sort_questions(&mut others);
    let wider = if found.is_empty() {
        list_wider_words(&others, search)
    } else {
        Vec::new()
    };
    (found, wider)
}

async fn list_own_posts(state: &AppState, workspace_id: Uuid) -> Result<Vec<Post>, DomainError> {
    match &state.marketing.posts.service {
        Some(service) => service.posts.list_posts(workspace_id).await,
        None => Ok(Vec::new()),
    }
}

pub async fn load_open_questions(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Vec<BuyerQuestion>, DomainError> {
    let Some(service) = &state.marketing.questions.service else {
        return Ok(Vec::new());
    };
    let brand = state.marketing.brands.find_watched(workspace_id).await?;
    let own = service.own.list_topics(workspace_id).await?;
    let mut topics = brand.list_question_topics();
    topics.extend(own.into_iter().map(|own| own.topic));
    let mut found = service.questions.list_questions(&topics).await?;
    remove_hidden(state, (workspace_id, &mut found)).await?;
    sort_questions(&mut found);
    Ok(found)
}

pub async fn load_question(state: &AppState, id: Uuid) -> Result<BuyerQuestion, DomainError> {
    let service = state.marketing.questions.find_service()?;
    let found = service.questions.find_question(id).await?;
    found.ok_or_else(|| DomainError::NotFound(QUESTION_MISSING.to_string()))
}

pub async fn load_question_text(
    state: &AppState,
    id: Option<Uuid>,
) -> Result<Option<String>, DomainError> {
    let Some(id) = id else {
        return Ok(None);
    };
    Ok(Some(load_question(state, id).await?.text))
}

#[utoipa::path(get, path = "/api/v1/questions", tag = "Marketing", security(("api_key" = [])),
    params(QuestionQuery),
    responses((status = 200, body = QuestionList,
                  description = "Starts the first look when kilat has no fresh one"),
              (status = 503, description = "The server has no source of questions")))]
pub async fn list_questions(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<QuestionQuery>,
) -> ApiResult<Json<QuestionList>> {
    let service = state.marketing.questions.find_service()?;
    let workspace_id = reader.0.workspace_id;
    let brand = state.marketing.brands.find_watched(workspace_id).await?;
    let topics = brand.list_question_topics();
    start_first_looks(&state, workspace_id, &topics).await?;
    let own = service.own.list_topics(workspace_id).await?;
    let mut all = topics.clone();
    all.extend(own.iter().map(|own| own.topic.clone()));
    let mut found = service.questions.list_questions(&all).await?;
    remove_hidden(&state, (workspace_id, &mut found)).await?;
    let (own, has_own_look) = load_own_looks(&state, (&own, &found)).await?;
    let (views, has_look) = load_topic_views(service, (&topics, &found)).await?;
    let is_looking = has_look || has_own_look;
    if !is_looking && !found.is_empty() {
        service.questions.save_visit(workspace_id).await?;
    }
    let last_seen_at = found.iter().map(|question| question.seen_at).max();
    let search = query.search.unwrap_or_default();
    let (found, wider) = split_by_search(found, &search);
    let posts = list_own_posts(&state, workspace_id).await?;
    let total = found.len();
    let items = found.into_iter().take(MOST_QUESTIONS);
    Ok(Json(QuestionList {
        topics: views,
        is_looking,
        total,
        last_seen_at,
        wider,
        own,
        look_credits: state.marketing.credits.as_ref().map(|row| row.rules.look),
        items: items.map(|question| build_view(question, &posts)).collect(),
    }))
}

#[utoipa::path(get, path = "/api/v1/questions/{id}", tag = "Marketing", security(("api_key" = [])),
    responses((status = 200, body = QuestionView), (status = 404)))]
pub async fn get_question(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<QuestionView>> {
    let question = load_question(&state, id).await?;
    let posts = list_own_posts(&state, reader.0.workspace_id).await?;
    Ok(Json(build_view(question, &posts)))
}
