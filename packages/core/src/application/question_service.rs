use std::sync::Arc;

use chrono::Utc;

use crate::domain::buyer_question::{
    build_questions, has_question, CommentedVideo, LookState, QuestionTopic,
};
use crate::domain::port::Result;
use crate::domain::question_port::{
    CommentReader, QuestionFinding, QuestionRepository, QuestionTask,
};

const MOST_COMMENTS: usize = 150;
const LONGEST_COMMENT: usize = 300;

pub struct QuestionService {
    pub questions: Arc<dyn QuestionRepository>,
    pub comments: Arc<dyn CommentReader>,
    pub finder: Arc<dyn QuestionFinding>,
}

fn build_asked_videos(mut videos: Vec<CommentedVideo>) -> Vec<CommentedVideo> {
    let most = MOST_COMMENTS / videos.len().max(1);
    for video in &mut videos {
        video.comments.retain(|comment| {
            has_question(&comment.text) && comment.text.chars().count() <= LONGEST_COMMENT
        });
        video.comments.truncate(most);
    }
    videos
}

impl QuestionService {
    async fn read_topic(&self, topic: &QuestionTopic) -> Result<LookState> {
        let videos = build_asked_videos(self.comments.read_comments(topic).await?);
        if videos.iter().all(|video| video.comments.is_empty()) {
            return Ok(LookState::Empty);
        }
        let known = self.questions.list_questions(std::slice::from_ref(topic));
        let known = known.await?.into_iter().map(|question| question.text);
        let known: Vec<String> = known.collect();
        let task = QuestionTask {
            topic,
            videos: &videos,
            known: &known,
        };
        let drafts = self.finder.find_questions(task).await?;
        let found = build_questions(topic, (&drafts, &videos), Utc::now());
        if found.is_empty() {
            return Ok(LookState::Empty);
        }
        self.questions.save_questions(&found).await?;
        Ok(LookState::Found)
    }

    pub async fn run_look(&self, topic: &QuestionTopic) -> Result<()> {
        let state = match self.read_topic(topic).await {
            Ok(state) => state,
            Err(error) => {
                tracing::warn!(word = topic.word, %error, "The look for questions failed.");
                LookState::Failed
            }
        };
        self.questions.save_look(topic, state).await
    }
}
