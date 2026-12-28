use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

use async_trait::async_trait;
use kilat_core::domain::article::{ArticlePart, ArticleWords};
use kilat_core::domain::carousel::CardWords;
use kilat_core::domain::email_words::{EmailDraft, EmailRequest};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::post::PostWords;
use kilat_core::domain::post_port::{PostWriting, SentenceProblem, WriteRequest};

use super::fake_email::build_draft;

const COPIED_TEXT: &str = "Harbor Roast does it on Monday.";

#[derive(Default)]
pub struct FakeWriter {
    pub is_broken: AtomicBool,
    pub is_plain: AtomicBool,
    pub copies: AtomicUsize,
    pub requests: Mutex<Vec<WriteRequest>>,
    pub short_texts: Mutex<Vec<String>>,
}

impl FakeWriter {
    fn build_short(&self) -> PostWords {
        let next = self.short_texts.lock().unwrap().pop();
        PostWords {
            first_line: "Fresh beans.".to_string(),
            text: next.unwrap_or_else(|| "Ours do.".to_string()),
            last_line: String::new(),
        }
    }
}

#[async_trait]
impl PostWriting for FakeWriter {
    async fn write_post(&self, request: &WriteRequest) -> Result<PostWords> {
        self.requests.lock().unwrap().push(request.clone());
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        if request.max_letters.is_some() {
            return Ok(self.build_short());
        }
        let copies = self.copies.load(Ordering::Relaxed);
        self.copies
            .store(copies.saturating_sub(1), Ordering::Relaxed);
        let line = request.is_line_change();
        let line = line.then(|| self.short_texts.lock().unwrap().pop());
        let text = if copies > 0 {
            COPIED_TEXT.to_string()
        } else {
            let is_plain = self.is_plain.load(Ordering::Relaxed);
            let text = ["Most bags do not say it. Ours do.", "Ours do."][usize::from(is_plain)];
            line.flatten().unwrap_or_else(|| text.to_string())
        };
        let change = request.change.as_ref();
        let wish = change.and_then(|(change, _)| change.wish.clone());
        Ok(PostWords {
            first_line: format!("Fresh beans, take {}", request.facts.product),
            text,
            last_line: wish.unwrap_or_else(|| "Try one bag".into()),
        })
    }

    async fn write_cards(&self, _: &WriteRequest, words: &PostWords) -> Result<Vec<CardWords>> {
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        let card = |large: &str, small: &str| CardWords {
            large: large.to_string(),
            small: small.to_string(),
        };
        Ok(vec![
            card(&words.first_line, "Swipe"),
            card("Old beans taste flat", "Most bags do not say it"),
            card("Ours do", ""),
            card("Now only $3", ""),
            card("Look at the date", ""),
            card("Try one bag", "Then smell it"),
        ])
    }

    async fn write_email(&self, request: &EmailRequest) -> Result<EmailDraft> {
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        Ok(build_draft(request))
    }

    async fn write_article(&self, request: &WriteRequest) -> Result<ArticleWords> {
        self.requests.lock().unwrap().push(request.clone());
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        let part = |heading: &str, text: &str| ArticlePart {
            heading: heading.to_string(),
            text: format!("{text}\n\n{}", "It is a good day for coffee. ".repeat(20)),
        };
        Ok(ArticleWords {
            title: request
                .question
                .clone()
                .unwrap_or_else(|| "How to read a bag".into()),
            parts: vec![
                part("", "Look at the day on the bag."),
                part("## What the day says", "Most bags do not say it. Ours do."),
                part("How we work", "We write the day by hand."),
            ],
        })
    }

    async fn list_problems(
        &self,
        _: &WriteRequest,
        sentences: &[String],
    ) -> Result<Vec<SentenceProblem>> {
        let rows = sentences.iter().enumerate();
        let found = rows.filter(|(_, text)| text.starts_with("Most bags"));
        let problems = found.map(|(position, _)| SentenceProblem {
            number: position + 1,
            true_sentence: "We write the day on each bag.".into(),
        });
        Ok(problems.collect())
    }
}
