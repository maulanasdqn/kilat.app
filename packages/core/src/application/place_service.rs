use super::post_service::PostService;
use crate::domain::error::DomainError;
use crate::domain::marketing::AdDraft;
use crate::domain::place_words::validate_length;
use crate::domain::port::Result;
use crate::domain::post::{ChangeRequest, Post, PostChange, PostWords};
use crate::domain::post_place::PostPlace;
use crate::domain::post_port::WriteRequest;

const MAX_TRIES: usize = 3;

fn build_short_request(post: &Post, request: &WriteRequest, max_letters: usize) -> WriteRequest {
    let change = ChangeRequest {
        change: PostChange::Shorter,
        wish: None,
    };
    WriteRequest {
        change: Some((change, post.words.clone())),
        max_letters: Some(max_letters),
        ..request.clone()
    }
}

impl PostService {
    pub async fn write_short(
        &self,
        post: &Post,
        (request, ad): (&WriteRequest, Option<&AdDraft>),
        place: PostPlace,
    ) -> Result<PostWords> {
        let name = place.get_name();
        let failed = DomainError::InvalidInput(format!(
            "kilat could not make this short enough. Write your own words for {name}."
        ));
        let Some(max) = place.find_max_letters() else {
            return Err(failed);
        };
        let request = build_short_request(post, request, max);
        for _ in 0..MAX_TRIES {
            let words = self.write_words(&request, ad).await?;
            if validate_length(place, &words).is_err() {
                continue;
            }
            if self.list_claims((post, &request), &words).await?.is_empty() {
                return Ok(words);
            }
        }
        Err(failed)
    }
}
