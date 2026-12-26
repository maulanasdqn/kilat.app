use std::sync::Arc;

use chrono::Utc;

use crate::domain::error::DomainError;
use crate::domain::left_match::LeftOut;
use crate::domain::marketing::AdDraft;
use crate::domain::port::Result;
use crate::domain::post::{Post, PostChange, PostClaim, PostState, PostWords};
use crate::domain::post_check::{is_too_close, list_open_claims, list_sentences};
use crate::domain::post_owner::{build_claim, build_owner_text, is_open_sentence};
use crate::domain::post_port::{PostRepository, PostWriting, WriteRequest};

const MAX_WRITES: usize = 3;
const STILL_CLOSE: &str = "The words are too close to the ad.";

pub struct PostService {
    pub posts: Arc<dyn PostRepository>,
    pub(super) writer: Arc<dyn PostWriting>,
}

impl PostService {
    pub fn new(posts: Arc<dyn PostRepository>, writer: Arc<dyn PostWriting>) -> Self {
        Self { posts, writer }
    }

    pub(super) async fn write_words(
        &self,
        request: &WriteRequest,
        ad: Option<&AdDraft>,
    ) -> Result<PostWords> {
        let facts = request.facts.build_text();
        let mut request = request.clone();
        if let Some((_, old)) = request.change.as_ref().filter(|_| request.is_line_change()) {
            request.found_words = request.find_wrong_words(old);
        }
        for turn in 1..=MAX_WRITES {
            let words = self.writer.write_post(&request).await?;
            let Some(words) = merge_change(&request, words) else {
                continue;
            };
            let words = words.build_clean()?;
            let is_close = ad.is_some_and(|ad| is_too_close(&words, ad, &facts));
            let is_copy = is_close || request.is_taken(&words);
            let wrong = request.find_wrong_words(&words);
            let is_new_find = turn < MAX_WRITES && request.found_words.is_empty();
            let example = request.find_example().filter(|_| turn < MAX_WRITES);
            let must_change = is_new_find || request.is_line_change();
            let has_wrong = must_change && !wrong.is_empty();
            if !is_copy && !has_wrong && example.is_none_or(|example| example.is_match(&words)) {
                return Ok(words);
            }
            request.is_too_close |= is_copy || !has_wrong;
            request.found_words = wrong;
        }
        Err(DomainError::Upstream(STILL_CLOSE.to_string()))
    }

    pub(super) async fn list_claims(
        &self,
        (post, request): (&Post, &WriteRequest),
        words: &PostWords,
    ) -> Result<Vec<PostClaim>> {
        let facts = &request.facts;
        let change = request.change.as_ref().map(|(change, _)| change);
        let owner_text = build_owner_text(post, change);
        let sentences = list_sentences(words);
        let problems = self.writer.list_problems(request, &sentences).await?;
        let mut claims = Vec::new();
        for (position, sentence) in sentences.iter().enumerate() {
            let mut found = problems.iter();
            let found = found.find(|problem| problem.number == position + 1);
            let old = post.claims.iter().find(|claim| claim.sentence == *sentence);
            if let Some(claim) = old {
                claims.push(claim.clone());
            } else if found.is_some() || is_open_sentence(sentence, facts) {
                let text = found.map(|problem| problem.true_sentence.as_str());
                let texts = (text.unwrap_or_default(), owner_text.as_str());
                claims.push(build_claim(sentence, texts, facts));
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
            claims: self.list_claims((post, request), &words).await?,
            ..post.clone()
        };
        let written = written.build_with_kept(request.find_wished_words(&words));
        Ok(Post {
            claims: list_open_claims(&written, &words, &request.facts),
            words,
            before: post.build_version(),
            state: PostState::Ready,
            problem: None,
            used_at: None,
            ..written
        })
    }

    pub async fn write_post(&self, post: Post, source: (&WriteRequest, Option<&AdDraft>)) -> bool {
        let id = post.id;
        let written = if post.article.is_some() {
            self.write_whole_article(&post, source.0).await
        } else {
            self.try_write(&post, source).await
        };
        let written = match written {
            Ok(written) => written,
            Err(error) => {
                self.save_failed(post, &error).await;
                return false;
            }
        };
        let saved = self.posts.save_post(&written).await;
        if let Err(error) = &saved {
            tracing::error!(%id, %error, "A post was not saved.");
        }
        saved.is_ok()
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

fn merge_change(request: &WriteRequest, words: PostWords) -> Option<PostWords> {
    Some(match &request.change {
        Some((change, old)) if change.change == PostChange::FirstLine => PostWords {
            first_line: words.first_line,
            ..old.clone()
        },
        Some((_, old)) if request.is_line_change() => {
            let wrong = LeftOut::build(&request.found_words, &request.language);
            old.replace_lines(&words, wrong)?
        }
        _ => words,
    })
}
