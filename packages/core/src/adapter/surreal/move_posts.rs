use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::post::Post;

const DELETE_LEFT: &str = "DELETE posts WHERE workspace_id = $workspace_id AND moved \
    AND <string>record::id(id) NOT IN $ids RETURN NONE";
const SAVE_POST: &str = "UPSERT type::record('posts', <uuid>$id) \
    CONTENT object::extend($post, { \
        workspace_id: $workspace_id, created_at: <datetime>$post.created_at, \
        started_at: <datetime>$post.started_at, \
        used_at: IF $post.used_at { <datetime>$post.used_at }, \
        due_at: IF $post.plan { <datetime>$post.plan.goes_out_at } \
    }) RETURN NONE";

fn build_row(post: &Post) -> Result<Value> {
    let row = serde_json::to_value(post);
    let mut row = row.map_err(|err| DomainError::Internal(err.into()))?;
    if let Some(fields) = row.as_object_mut() {
        fields.remove("id");
    }
    Ok(row)
}

pub async fn save_moved_posts(
    store: &SurrealStore,
    workspace_id: Uuid,
    posts: &[Post],
) -> Result<()> {
    let ids: Vec<Uuid> = posts.iter().map(|post| post.id).collect();
    let vars = json!({ "workspace_id": workspace_id, "ids": ids });
    store.run(DELETE_LEFT, vars).await?;
    for post in posts {
        let row = build_row(post)?;
        let vars = json!({ "workspace_id": workspace_id, "id": post.id, "post": row });
        store.run(SAVE_POST, vars).await?;
    }
    Ok(())
}
