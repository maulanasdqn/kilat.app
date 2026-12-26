use async_trait::async_trait;
use serde_json::json;

use super::post_repo::{build_post_vars, SAVE_POST};
use super::retry::try_conflict_again;
use super::{SurrealPostRepository, ROW_FIELDS};
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_yes::YesStep;
use crate::domain::yes_news::{YesNews, YesRepository};

const LIST_NEWS: &str = "FROM posts WHERE yes_step IN ['waits', 'change', 'given'] \
    AND !yes_mail_at AND due_at AND !is_deleted AND !fn::is_closed(workspace_id) \
    ORDER BY yes_step_at LIMIT 500";
const TAKE_NEWS: &str = "RETURN array::len((UPDATE type::record('posts', <uuid>$id) \
    SET yes_mail_at = time::now() WHERE yes_step = $step AND !yes_mail_at \
    RETURN VALUE workspace_id))";

#[async_trait]
impl YesRepository for SurrealPostRepository {
    async fn list_yes_news(&self) -> Result<Vec<YesNews>> {
        let query = format!("SELECT {ROW_FIELDS} {LIST_NEWS}");
        self.store.load_rows(&query, json!({})).await
    }

    async fn take_yes_news(&self, news: &YesNews) -> Result<bool> {
        let post = &news.owned.post;
        let vars = json!({ "id": post.id, "step": post.find_yes_step() });
        let take = || self.store.load_count(TAKE_NEWS, vars.clone());
        Ok(try_conflict_again(take).await? == 1)
    }

    async fn save_answer(&self, post: &Post, old: YesStep) -> Result<bool> {
        let update = format!("{SAVE_POST} AND yes_step = $old RETURN VALUE workspace_id");
        let query = format!("RETURN array::len(({update}))");
        let mut vars = build_post_vars(post);
        vars["old"] = json!(old);
        let save = || self.store.load_count(&query, vars.clone());
        Ok(try_conflict_again(save).await? == 1)
    }
}
