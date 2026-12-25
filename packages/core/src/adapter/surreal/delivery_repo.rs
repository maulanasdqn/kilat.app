use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::{SurrealPostRepository, ROW_FIELDS};
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_delivery::{find_oldest_send, Delivery, DeliveryRepository};
use crate::domain::post_place::PostedPlace;
use crate::domain::post_plan::OwnedPost;

const SENDABLE: &str = "FROM posts WHERE due_at <= <datetime>$now AND !is_deleted \
    AND state = 'ready' AND array::len(plan.auto_places ?? []) > 0 AND !delivery.problem \
    AND !type::record('tenants', <uuid>workspace_id).removed_at \
    ORDER BY due_at LIMIT 100";
const TAKE_POST: &str = "RETURN array::len((UPDATE type::record('posts', <uuid>$id) \
    SET delivery = $taken WHERE !is_deleted AND (delivery.tries ?? 0) = $tries \
    AND !delivery.problem AND array::len(plan.auto_places ?? []) > 0 \
    AND !type::record('tenants', <uuid>workspace_id).removed_at RETURN VALUE workspace_id))";
const SAVE_DELIVERY: &str = "UPDATE type::record('posts', <uuid>$id) SET delivery = $delivery \
    WHERE !is_deleted RETURN NONE";
const SAVE_SENT: &str = "RETURN {
    LET $row = (SELECT * FROM ONLY type::record('posts', <uuid>$id));
    IF !$row OR $row.is_deleted { RETURN NONE; };
    LET $places = array::complement($row.plan.places ?? [], [$sent.place]);
    LET $auto = array::complement($row.plan.auto_places ?? [], [$sent.place]);
    LET $is_over = array::len($places) = 0;
    UPDATE $row.id SET posted = array::append(posted ?? [], $sent),
        used_at = <datetime>$sent.posted_at, delivery = { tries: 0, sent: $sent },
        due_at = IF $is_over { NONE } ELSE { due_at },
        plan = IF $is_over { NONE } ELSE {
            object::extend(plan, { places: $places, auto_places: $auto })
        } RETURN NONE;
}";
const OPEN_PLANS: &str = "UPDATE posts SET plan.auto_places = ['wordpress'], \
    delivery = { tries: 0, draft_id: delivery.draft_id } \
    WHERE workspace_id = $workspace AND !is_deleted AND !moved \
    AND 'wordpress' IN (plan.places ?? []) AND (due_at > <datetime>$now \
        OR (due_at > <datetime>$oldest AND array::len(plan.auto_places ?? []) > 0)) RETURN NONE";
const CLOSE_PLANS: &str = "UPDATE posts SET plan.auto_places = [], delivery = NONE \
    WHERE workspace_id = $workspace AND array::len(plan.auto_places ?? []) > 0 RETURN NONE";

#[async_trait]
impl DeliveryRepository for SurrealPostRepository {
    async fn list_sendable(&self, now: DateTime<Utc>) -> Result<Vec<OwnedPost>> {
        let query = format!("SELECT {ROW_FIELDS} {SENDABLE}");
        self.store.load_rows(&query, json!({ "now": now })).await
    }

    async fn try_take_post(&self, post: &Post, taken: &Delivery) -> Result<bool> {
        let tries = post.delivery.as_ref().map_or(0, |old| old.tries);
        let vars = json!({ "id": post.id, "tries": tries, "taken": taken });
        let count = try_conflict_again(|| self.store.load_count(TAKE_POST, vars.clone())).await?;
        Ok(count == 1)
    }

    async fn save_delivery(&self, post_id: Uuid, delivery: &Delivery) -> Result<()> {
        let vars = json!({ "id": post_id, "delivery": delivery });
        try_conflict_again(|| self.store.run(SAVE_DELIVERY, vars.clone())).await
    }

    async fn save_sent(&self, post_id: Uuid, posted: &PostedPlace) -> Result<()> {
        let vars = json!({ "id": post_id, "sent": posted });
        try_conflict_again(|| self.store.run(SAVE_SENT, vars.clone())).await
    }

    async fn open_blog_plans(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()> {
        let vars = json!({
            "workspace": workspace_id, "now": now, "oldest": find_oldest_send(now),
        });
        try_conflict_again(|| self.store.run(OPEN_PLANS, vars.clone())).await
    }

    async fn close_blog_plans(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "workspace": workspace_id });
        try_conflict_again(|| self.store.run(CLOSE_PLANS, vars.clone())).await
    }
}
