use chrono::{DateTime, Utc};
use kilat_core::application::question_service::QuestionService;
use kilat_core::domain::buyer_question::{BuyerQuestion, LookState, QuestionLook, QuestionTopic};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::wider_words::list_search_parts;
use serde::Serialize;

const MOST_WIDER: usize = 3;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TopicView {
    pub word: String,
    pub country: String,
    pub state: LookState,
    pub looked_at: DateTime<Utc>,
    pub videos: usize,
    pub questions: usize,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct WiderWord {
    pub word: String,
    pub questions: usize,
}

pub fn has_all_words(question: &BuyerQuestion, search: &str) -> bool {
    let text = format!("{} {}", question.text, question.topic.word).to_lowercase();
    let search = search.to_lowercase();
    search.split_whitespace().all(|word| text.contains(word))
}

fn count_fits(found: &[BuyerQuestion], search: &str) -> usize {
    let fits = found
        .iter()
        .filter(|question| has_all_words(question, search));
    fits.count()
}

pub fn list_wider_words(found: &[BuyerQuestion], search: &str) -> Vec<WiderWord> {
    let mut wider: Vec<WiderWord> = Vec::new();
    if count_fits(found, search) > 0 {
        return wider;
    }
    for word in list_search_parts(search) {
        let questions = count_fits(found, &word);
        let is_known = wider
            .iter()
            .any(|known| known.questions == questions && known.word.contains(&word));
        if questions > 0 && !is_known {
            wider.push(WiderWord { word, questions });
        }
    }
    wider.truncate(MOST_WIDER);
    wider
}

fn build_topic_view(look: QuestionLook, found: &[BuyerQuestion]) -> TopicView {
    let is_late = look.state == LookState::Running && look.is_due(Utc::now());
    let questions = found.iter().filter(|question| question.topic == look.topic);
    TopicView {
        questions: questions.count(),
        state: if is_late {
            LookState::Failed
        } else {
            look.state
        },
        word: look.topic.word,
        country: look.topic.country,
        looked_at: look.started_at,
        videos: look.videos,
    }
}

pub async fn load_topic_views(
    service: &QuestionService,
    (topics, found): (&[QuestionTopic], &[BuyerQuestion]),
) -> Result<(Vec<TopicView>, bool), DomainError> {
    let looks = service.questions.list_looks(topics).await?;
    let now = Utc::now();
    let is_looking = looks.iter().any(|look| look.is_running(now));
    let views = looks.into_iter().map(|look| build_topic_view(look, found));
    Ok((views.collect(), is_looking))
}
