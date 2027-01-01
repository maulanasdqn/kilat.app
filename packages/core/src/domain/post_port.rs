use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::article::{ArticleWords, ArticleWork};
use super::carousel::CardWords;
use super::email_words::{EmailDraft, EmailRequest};
use super::port::Result;
use super::post::{ChangeRequest, Post, PostChange, PostProduct, PostWords};
use super::post_batch::BatchRepository;
use super::post_lesson::{PostExample, PostOpening};
use super::post_list::{PostCounts, PostGroup, PostSearch};
use super::post_plan::{OwnedPost, PlanTurn};
use super::post_result::ResultRepository;
use super::post_stock::StockRepository;
use super::product_angle::ProductAngle;
use super::weekly_posts::WeeklyRepository;
use super::yes_news::YesRepository;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct AdReasons {
    pub start: String,
    pub offer: String,
    pub last_sentence: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PostFacts {
    pub brand: String,
    pub sells: String,
    pub product: String,
    pub price: Option<String>,
    pub product_text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub facts_of_the_brand: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub way_to_buy: Option<String>,
    pub words_of_the_owner: Option<String>,
    pub is_new: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostDraft {
    pub ad_id: Option<Uuid>,
    pub idea: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub question_id: Option<Uuid>,
    pub like_id: Option<Uuid>,
    pub opening: Option<PostOpening>,
    #[serde(default)]
    pub angle: Option<ProductAngle>,
    pub product: PostProduct,
    pub language: String,
    #[serde(default)]
    pub copy_of: Option<Uuid>,
    #[serde(default)]
    pub article: Option<ArticleWork>,
}

impl PostDraft {
    #[must_use]
    pub fn build_copy(source: &Post) -> Self {
        Self {
            ad_id: source.ad_id,
            idea: source.idea.clone(),
            theme: source.theme.clone(),
            question_id: source.question_id,
            like_id: source.like_id,
            opening: source.opening,
            angle: source.angle,
            product: source.product.clone(),
            language: source.language.clone(),
            copy_of: Some(source.id),
            article: None,
        }
    }

    #[must_use]
    pub fn build_article(source: &Post) -> Self {
        Self {
            ad_id: None,
            like_id: None,
            opening: None,
            article: Some(ArticleWork::build_from(source)),
            ..Self::build_copy(source)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriteRequest {
    pub workspace_id: Option<Uuid>,
    pub reasons: Option<AdReasons>,
    pub facts: PostFacts,
    pub buyers: String,
    pub tone: String,
    pub language: String,
    pub change: Option<(ChangeRequest, PostWords)>,
    pub is_too_close: bool,
    pub max_letters: Option<usize>,
    pub theme: Option<String>,
    pub question: Option<String>,
    pub example: Option<PostExample>,
    pub taken_lines: Vec<String>,
    pub left_out: Vec<String>,
    pub found_words: Vec<String>,
}

impl WriteRequest {
    pub fn is_taken(&self, words: &PostWords) -> bool {
        let line = words.first_line.trim().to_lowercase();
        let mut taken = self.taken_lines.iter();
        taken.any(|other| other.trim().to_lowercase() == line)
    }

    pub fn find_example(&self) -> Option<&PostExample> {
        let change = self.change.as_ref().map(|(request, _)| request.change);
        let is_new = change.is_none_or(|change| change == PostChange::Again);
        let has_room = self.max_letters.is_none();
        self.example.as_ref().filter(|_| is_new && has_room)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SentenceProblem {
    pub number: usize,
    #[serde(default)]
    pub true_sentence: String,
}

#[async_trait]
pub trait PostWriting: Send + Sync {
    async fn write_post(&self, request: &WriteRequest) -> Result<PostWords>;
    async fn list_problems(
        &self,
        request: &WriteRequest,
        sentences: &[String],
    ) -> Result<Vec<SentenceProblem>>;
    async fn write_cards(
        &self,
        request: &WriteRequest,
        words: &PostWords,
    ) -> Result<Vec<CardWords>>;
    async fn write_email(&self, request: &EmailRequest) -> Result<EmailDraft>;
    async fn write_article(&self, request: &WriteRequest) -> Result<ArticleWords>;
}

#[async_trait]
pub trait PostRepository:
    ResultRepository + BatchRepository + WeeklyRepository + YesRepository + StockRepository
{
    async fn create_post(&self, workspace_id: Uuid, draft: &PostDraft) -> Result<Post>;
    async fn find_post(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Post>>;
    async fn find_copy(&self, workspace_id: Uuid, copy: (Uuid, bool)) -> Result<Option<Post>>;
    async fn list_posts(&self, workspace_id: Uuid) -> Result<Vec<Post>>;
    async fn list_ad_posts(&self, workspace_id: Uuid, ad_ids: &[Uuid]) -> Result<Vec<Post>>;
    async fn list_group(
        &self,
        workspace_id: Uuid,
        filter: (PostGroup, &PostSearch),
        max: usize,
    ) -> Result<Vec<Post>>;
    async fn count_groups(&self, workspace_id: Uuid, search: &PostSearch) -> Result<PostCounts>;
    async fn count_posts(&self, workspace_id: Uuid, since: DateTime<Utc>) -> Result<i64>;
    async fn save_post(&self, post: &Post) -> Result<()>;
    async fn list_planned(&self, workspace_id: Uuid) -> Result<Vec<Post>>;
    async fn take_due(
        &self,
        turn: PlanTurn,
        limits: (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Vec<OwnedPost>>;
    async fn save_phoned(&self, post_id: Uuid, due_at: DateTime<Utc>) -> Result<()>;
    async fn delete_post(&self, workspace_id: Uuid, id: Uuid) -> Result<()>;
}

impl PostFacts {
    pub fn build_shop_text(&self) -> String {
        let shop = [&self.brand, &self.sells, &self.product, &self.product_text];
        let shop = shop.into_iter().chain(&self.price);
        let brand = self.facts_of_the_brand.iter().chain(&self.way_to_buy);
        let lines: Vec<&str> = shop.chain(brand).map(String::as_str).collect();
        lines.join("\n")
    }

    pub fn build_text(&self) -> String {
        let words = self.words_of_the_owner.as_deref().unwrap_or_default();
        format!("{}\n{words}", self.build_shop_text())
    }
}
