use crate::api::plan_types::PostReview;
use crate::api::post_types::Post;
use crate::views::format::format_noun_count;

#[derive(Clone, Debug, PartialEq)]
pub enum ReviewStep {
    Planned(PostReview, String),
    Later,
    Changed,
    Deleted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LastStep {
    Planned { id: String, line: String },
    Changed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewTurn {
    pub planned: usize,
    last: Option<LastStep>,
    later: Vec<String>,
    changed: Vec<String>,
}

impl ReviewTurn {
    fn is_later(&self, post: &Post) -> bool {
        self.later.contains(&post.id)
    }

    pub fn find_shown(&self, posts: &[Post]) -> Option<Post> {
        let open = posts.iter().filter(|post| !self.is_later(post));
        let find_turn = |post: &&Post| self.changed.iter().position(|id| *id == post.id);
        open.min_by_key(|post| find_turn(post).map_or(0, |turn| turn + 1))
            .cloned()
    }

    pub fn find_last(&self, shown: Option<&Post>) -> Option<LastStep> {
        let is_same = shown.is_some_and(|post| self.changed.last() == Some(&post.id));
        let last = self.last.clone();
        last.filter(|step| *step != LastStep::Changed || !is_same)
    }

    pub fn count_later(&self, posts: &[Post]) -> usize {
        posts.iter().filter(|post| self.is_later(post)).count()
    }

    pub fn format_place(&self, posts: &[Post]) -> String {
        let number = self.planned + self.count_later(posts) + 1;
        format!("Post {number} of {}", self.planned + posts.len())
    }

    pub fn add_step(&mut self, id: String, step: &ReviewStep) {
        self.last = None;
        match step {
            ReviewStep::Planned(_, line) => {
                let line = line.clone();
                self.planned += 1;
                self.last = Some(LastStep::Planned { id, line });
            }
            ReviewStep::Changed => {
                self.changed.retain(|changed| *changed != id);
                self.changed.push(id);
                self.last = Some(LastStep::Changed);
            }
            ReviewStep::Later => self.later.push(id),
            ReviewStep::Deleted => {}
        }
    }

    pub fn reset_later(&mut self) {
        self.later.clear();
    }

    pub fn delete_last(&mut self) {
        self.planned = self.planned.saturating_sub(1);
        self.last = None;
    }
}

pub fn format_post_count(count: usize) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "post")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReviewEnd {
    pub planned: usize,
    pub open: usize,
    pub must_get_yes: bool,
    pub has_week_plans: bool,
}

pub fn format_review_end(end: ReviewEnd) -> String {
    match end.planned {
        1 if end.must_get_yes => "Your post waits for a yes".to_string(),
        planned if end.must_get_yes && planned > 0 => {
            format!("{} wait for a yes", format_post_count(planned))
        }
        0 if end.open == 0 && end.has_week_plans => "All your posts are planned".to_string(),
        0 => "No post is planned yet".to_string(),
        1 => "Your post is planned".to_string(),
        planned => format!("{} are planned", format_post_count(planned)),
    }
}

pub fn format_open_count(open: usize) -> Option<String> {
    let verb = if open == 1 { "has" } else { "have" };
    (open > 0).then(|| format!("{} still {verb} no plan", format_post_count(open)))
}

pub fn format_ready_line(ready: usize) -> Option<(String, &'static str)> {
    match ready {
        0 => None,
        1 => Some(("1 post is ready".to_string(), "Plan it")),
        ready => Some((
            format!("{} are ready", format_post_count(ready)),
            "Plan them",
        )),
    }
}

#[cfg(test)]
#[path = "review_turn_tests.rs"]
mod tests;
