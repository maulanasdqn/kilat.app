use crate::application::post_service::PostService;
use crate::domain::article::{ArticleWords, ArticleWork};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::post::{Post, PostState};
use crate::domain::post_check::list_open_claims;
use crate::domain::post_port::WriteRequest;

const MAX_WRITES: usize = 2;
const TOO_SHORT: &str = "The article is too short.";

impl PostService {
    async fn write_article_words(&self, request: &WriteRequest) -> Result<ArticleWords> {
        let mut request = request.clone();
        for turn in 1..=MAX_WRITES {
            let words = self.writer.write_article(&request).await?;
            let Ok(words) = words.remove_code_signs().build_clean() else {
                continue;
            };
            let wrong = request.find_wrong_words(&words.build_words());
            if words.is_whole() && (wrong.is_empty() || turn == MAX_WRITES) {
                return Ok(words);
            }
            request.found_words = wrong;
        }
        Err(DomainError::Upstream(TOO_SHORT.to_string()))
    }

    pub(super) async fn write_whole_article(
        &self,
        post: &Post,
        request: &WriteRequest,
    ) -> Result<Post> {
        let article = self.write_article_words(request).await?;
        let work = post.article.clone().unwrap_or_default();
        let words = article.build_words();
        let written = Post {
            claims: self.list_claims((post, request), &words).await?,
            article: Some(ArticleWork::build_with(&work, &article)),
            ..post.clone()
        };
        let written = written.build_with_kept(request.find_wished_words(&words));
        Ok(Post {
            claims: list_open_claims(&written, &words, &request.facts),
            words,
            state: PostState::Ready,
            problem: None,
            ..written
        })
    }
}
