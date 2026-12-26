use crate::application::post_service::PostService;
use crate::domain::carousel::CardWords;
use crate::domain::carousel_check::{build_card_facts, build_short_rows, build_true_rows};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_port::{SentenceProblem, WriteRequest};

const MAX_WRITES: usize = 3;
const STILL_OPEN: &str = "The words of the pictures are not good.";

impl PostService {
    async fn list_card_problems(
        &self,
        request: &WriteRequest,
        rows: &[CardWords],
    ) -> Result<Vec<SentenceProblem>> {
        let texts = rows.iter().flat_map(|row| [&row.large, &row.small]);
        let texts = texts.enumerate().filter(|(_, text)| !text.is_empty());
        let (places, sentences): (Vec<usize>, Vec<String>) =
            texts.map(|(place, text)| (place + 1, text.clone())).unzip();
        let found = self.writer.list_problems(request, &sentences).await?;
        let found = found.into_iter().filter_map(|problem| {
            let number = *places.get(problem.number.checked_sub(1)?)?;
            Some(SentenceProblem { number, ..problem })
        });
        Ok(found.collect())
    }

    pub async fn write_cards(
        &self,
        post: &Post,
        request: &WriteRequest,
        can_show: &(dyn Fn(&str) -> bool + Send + Sync),
    ) -> Result<Vec<CardWords>> {
        let mut request = WriteRequest {
            facts: build_card_facts(&request.facts, post),
            ..request.clone()
        };
        for turn in 1..=MAX_WRITES {
            let rows = self.writer.write_cards(&request, &post.words).await?;
            let rows = build_short_rows(rows);
            let problems = self.list_card_problems(&request, &rows).await?;
            let rows = build_true_rows(&rows, &problems, (&request.facts, &can_show));
            let Some(rows) = rows else { continue };
            let wrong = request.find_wrong_cards(&post.words, &rows);
            if wrong.is_empty() || !request.found_words.is_empty() || turn == MAX_WRITES {
                return Ok(rows);
            }
            request.found_words = wrong;
        }
        Err(DomainError::Upstream(STILL_OPEN.to_string()))
    }
}
