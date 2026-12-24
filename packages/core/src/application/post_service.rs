use std::sync::Arc;

use chrono::Utc;

use crate::domain::error::DomainError;
use crate::domain::marketing::AdDraft;
use crate::domain::port::Result;
use crate::domain::post::{Post, PostChange, PostClaim, PostState, PostWords};
use crate::domain::post_check::{
    build_true_claim, has_unknown_number, is_too_close, list_open_claims, list_sentences,
};
use crate::domain::post_port::{PostRepository, PostWriting, WriteRequest};

const MAX_WRITES: usize = 3;
const STILL_CLOSE: &str = "The words are too close to the ad.";

pub struct PostService {
    pub posts: Arc<dyn PostRepository>,
    writer: Arc<dyn PostWriting>,
}

impl PostService {
    pub fn new(posts: Arc<dyn PostRepository>, writer: Arc<dyn PostWriting>) -> Self {
        Self { posts, writer }
    }

    async fn write_words(&self, request: &WriteRequest, ad: Option<&AdDraft>) -> Result<PostWords> {
        let facts = request.facts.build_text();
        let mut request = request.clone();
        for _ in 0..MAX_WRITES {
            let words = self.writer.write_post(&request).await?;
            let words = merge_change(&request, words).build_clean()?;
            if !ad.is_some_and(|ad| is_too_close(&words, ad, &facts)) {
                return Ok(words);
            }
            request.is_too_close = true;
        }
        Err(DomainError::Upstream(STILL_CLOSE.to_string()))
    }

    async fn list_claims(
        &self,
        request: &WriteRequest,
        words: &PostWords,
    ) -> Result<Vec<PostClaim>> {
        let facts = request.facts.build_text();
        let sentences = list_sentences(words);
        let problems = self.writer.list_problems(request, &sentences).await?;
        let mut claims = Vec::new();
        for (position, sentence) in sentences.iter().enumerate() {
            let mut found = problems.iter();
            let found = found.find(|problem| problem.number == position + 1);
            if found.is_some() || has_unknown_number(sentence, &facts) {
                let text = found.map(|problem| problem.true_sentence.as_str());
                claims.push(build_true_claim(sentence, text.unwrap_or_default(), &facts));
            }
        }
        Ok(claims)
    }

    async fn try_write(
        &self,
        post: &Post,
        (request, ad): (&WriteRequest, Option<&AdDraft>),
    ) -> Result<Post> {
        let words = self.write_words(request, ad).await?;
        let written = Post {
            claims: self.list_claims(request, &words).await?,
            ..post.clone()
        };
        let facts = request.facts.build_text();
        Ok(Post {
            claims: list_open_claims(&written, &words, &facts),
            words,
            before: post.build_version(),
            state: PostState::Ready,
            problem: None,
            used_at: None,
            ..written
        })
    }

    pub async fn write_post(&self, post: Post, source: (&WriteRequest, Option<&AdDraft>)) {
        let id = post.id;
        let written = match self.try_write(&post, source).await {
            Ok(written) => written,
            Err(error) => return self.save_failed(post, &error).await,
        };
        if let Err(error) = self.posts.save_post(&written).await {
            tracing::error!(%id, %error, "A post was not saved.");
        }
    }

    pub async fn save_failed(&self, post: Post, reason: &DomainError) {
        let id = post.id;
        tracing::warn!(%id, error = %reason, "The writer did not finish a post.");
        if let Err(error) = self.posts.save_post(&post.build_failed()).await {
            tracing::error!(%id, %error, "A post was not saved.");
        }
    }

    pub async fn start_write(&self, post: Post, change_count: i64) -> Result<Post> {
        let started = Post {
            state: PostState::Writing,
            problem: None,
            change_count: post.change_count + change_count,
            started_at: Utc::now(),
            ..post
        };
        self.posts.save_post(&started).await?;
        Ok(started)
    }
}

fn merge_change(request: &WriteRequest, words: PostWords) -> PostWords {
    match &request.change {
        Some((request, old)) if request.change == PostChange::FirstLine => PostWords {
            first_line: words.first_line,
            ..old.clone()
        },
        _ => words,
    }
}
