use crate::application::post_service::PostService;
use crate::domain::email_words::{EmailDraft, EmailRequest};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::post_port::WriteRequest;
use crate::domain::sentences::split_sentences;

const MAX_WRITES: usize = 4;
const TURN_WITH_NO_SITE: usize = 3;
const STILL_WRONG: &str = "The email did not pass the test of its facts.";

impl PostService {
    async fn list_untrue(&self, request: &EmailRequest, draft: &EmailDraft) -> Result<Vec<String>> {
        let words = draft.build_words();
        let sentences: Vec<String> = words.text.lines().flat_map(split_sentences).collect();
        let known = WriteRequest {
            workspace_id: request.workspace_id,
            facts: request.build_known(draft),
            language: "English".to_string(),
            ..WriteRequest::default()
        };
        let problems = self.writer.list_problems(&known, &sentences).await?;
        let find = |number: usize| sentences.get(number.checked_sub(1)?);
        let untrue = problems.iter().filter_map(|problem| find(problem.number));
        Ok(untrue
            .map(|sentence| format!("No fact shows this: {sentence}"))
            .collect())
    }

    pub async fn write_email(&self, request: &EmailRequest) -> Result<EmailDraft> {
        let mut request = request.clone();
        for turn in 1..=MAX_WRITES {
            if turn >= TURN_WITH_NO_SITE {
                request.site_text = String::new();
            }
            let draft = self.writer.write_email(&request).await?;
            let draft = draft.build_true(&request);
            let mut problems = request.list_problems(&draft);
            if problems.is_empty() {
                problems = self.list_untrue(&request, &draft).await?;
            }
            if problems.is_empty() {
                return Ok(draft);
            }
            request.problems = problems;
        }
        Err(DomainError::Upstream(STILL_WRONG.to_string()))
    }
}
