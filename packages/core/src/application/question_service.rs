use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::domain::buyer_question::{
    build_questions, has_question, BuyerQuestion, CommentedVideo, LookState, QuestionTopic,
};
use crate::domain::own_question::{OwnQuestionRepository, OwnTopic};
use crate::domain::port::Result;
use crate::domain::question_port::{
    CommentReader, LookEnd, QuestionFinding, QuestionRepository, QuestionTask,
};

const MOST_COMMENTS: usize = 150;
const LONGEST_COMMENT: usize = 300;

pub struct QuestionService {
    pub questions: Arc<dyn QuestionRepository>,
    pub comments: Arc<dyn CommentReader>,
    pub finder: Arc<dyn QuestionFinding>,
    pub own: Arc<dyn OwnQuestionRepository>,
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

type OwnLook<'a> = Option<(Uuid, &'a OwnTopic)>;

impl QuestionService {
    async fn remove_lost_comments(&self, old: Vec<BuyerQuestion>) -> Result<()> {
        let links: Vec<String> = old
            .iter()
            .flat_map(BuyerQuestion::list_comments)
            .cloned()
            .collect();
        if links.is_empty() {
            return Ok(());
        }
        let open = self.comments.list_open_comments(&links).await?;
        let left = old
            .into_iter()
            .map(|question| question.remove_lost_comments(&open));
        let (kept, empty): (Vec<_>, Vec<_>) =
            left.partition(|question| !question.places.is_empty());
        let empty: Vec<Uuid> = empty.iter().map(|question| question.id).collect();
        self.questions.delete_questions(&empty).await?;
        self.questions.save_questions(&kept).await
    }

    async fn read_topic(&self, (topic, own): (&QuestionTopic, OwnLook<'_>)) -> Result<LookEnd> {
        let videos = build_asked_videos(self.comments.read_comments(topic).await?);
        let mut end = LookEnd {
            state: LookState::Empty,
            videos: videos.len(),
        };
        let known = self
            .questions
            .list_questions(std::slice::from_ref(topic))
            .await?;
        let mut found = Vec::new();
        if videos.iter().any(|video| !video.comments.is_empty()) {
            let texts: Vec<String> = known.iter().map(|question| question.text.clone()).collect();
            let topic_text = own.map(|(_, own)| own.text.as_str());
            let task = QuestionTask {
                workspace_id: own.map(|(id, _)| id),
                product: own
                    .and_then(|(_, own)| own.product.as_deref())
                    .unwrap_or(&topic.word),
                question: topic_text,
                videos: &videos,
                known: &texts,
            };
            let drafts = self.finder.find_questions(task).await?;
            found = build_questions(topic, (&drafts, &videos), Utc::now());
        }
        if !found.is_empty() {
            self.questions.save_questions(&found).await?;
            end.state = LookState::Found;
        }
        let is_old = |old: &BuyerQuestion| found.iter().all(|question| question.id != old.id);
        let old = known.into_iter().filter(is_old).collect();
        if let Err(error) = self.remove_lost_comments(old).await {
            tracing::warn!(word = topic.word, %error, "The old comments were not read again.");
        }
        Ok(end)
    }

    pub async fn run_look(&self, topic: &QuestionTopic) -> Result<()> {
        self.save_look_end((topic, None)).await
    }

    pub async fn run_own_look(&self, workspace_id: Uuid, own: &OwnTopic) -> Result<()> {
        self.save_look_end((&own.topic, Some((workspace_id, own))))
            .await
    }

    async fn save_look_end(&self, (topic, own): (&QuestionTopic, OwnLook<'_>)) -> Result<()> {
        let end = match self.read_topic((topic, own)).await {
            Ok(end) => end,
            Err(error) => {
                tracing::warn!(word = topic.word, %error, "The look for questions failed.");
                LookState::Failed.into()
            }
        };
        self.questions.save_look(topic, end).await
    }
}
