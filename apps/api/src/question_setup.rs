use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_api::http::marketing::questions::QuestionSetup;
use kilat_core::adapter::surreal::{
    SurrealOwnQuestionRepository, SurrealQuestionRepository, SurrealStore,
};
use kilat_core::application::question_service::QuestionService;
use kilat_insights::chat::ChatApi;
use kilat_insights::question_finder::QuestionFinder;
use kilat_sources::youtube::{YoutubeReader, YOUTUBE_URL};

use crate::get_env_or;

pub fn build_question_setup(
    store: &SurrealStore,
    chat: Option<Arc<ChatApi>>,
) -> Result<QuestionSetup> {
    let api_key = get_env_or("YOUTUBE_API_KEY", "");
    let daily_looks = get_env_or("QUESTION_DAILY_LIMIT", "90")
        .parse()
        .context("QUESTION_DAILY_LIMIT must be a number")?;
    let service = chat.filter(|_| !api_key.is_empty()).map(|chat| {
        let base_url = get_env_or("YOUTUBE_URL", YOUTUBE_URL);
        Arc::new(QuestionService {
            questions: Arc::new(SurrealQuestionRepository::new(store.clone())),
            comments: Arc::new(YoutubeReader::new(base_url, api_key)),
            finder: Arc::new(QuestionFinder::new(chat)),
            own: Arc::new(SurrealOwnQuestionRepository::new(store.clone())),
        })
    });
    Ok(QuestionSetup {
        service,
        daily_looks,
    })
}
