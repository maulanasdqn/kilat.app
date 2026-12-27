use std::fmt::Write;

use serde_json::{json, Value};
use uuid::Uuid;

use super::ROW_FIELDS;
use crate::domain::post_list::{PostGroup, PostSearch};

const HAS_POSTED: &str = "(used_at OR array::len(posted ?? []) > 0)";
const TEXT: &str = "string::lowercase(string::join(' ', words.first_line ?? '', \
    words.text ?? '', words.last_line ?? '', product.title ?? ''))";
const TASK_ORDER: &str = "IF array::len(claims ?? []) > 0 OR array::len(video.claims ?? []) > 0 OR stock_stop.step = 'back' \
    THEN 0 ELSE IF state = 'failed' THEN 1 ELSE IF state = 'writing' THEN 2 ELSE 3 END";
const LAST_POSTED: &str = "IF array::len(posted ?? []) > 0 \
    THEN <datetime>array::max(posted.map(|$row| <datetime>$row.posted_at)) ELSE used_at END";

fn build_filter(search: &PostSearch) -> String {
    let mut filter = "workspace_id = $workspace_id AND !is_deleted".to_string();
    for place in 0..search.words.len() {
        let _ = write!(filter, " AND string::contains({TEXT}, $words[{place}])");
    }
    filter
}

pub fn build_vars(workspace_id: Uuid, search: &PostSearch) -> Value {
    json!({ "workspace_id": workspace_id, "words": search.words })
}

pub fn build_group_query(group: PostGroup, search: &PostSearch, max: usize) -> String {
    let filter = build_filter(search);
    let (more, order) = match group {
        PostGroup::All => (String::new(), "created_at DESC"),
        PostGroup::Ready => (
            format!(" AND !due_at AND !{HAS_POSTED}"),
            "task_order ASC, created_at DESC",
        ),
        PostGroup::Planned => (" AND due_at".to_string(), "due_at ASC"),
        PostGroup::WentOut => (
            format!(" AND !due_at AND {HAS_POSTED}"),
            "last_posted_at DESC",
        ),
    };
    format!(
        "SELECT {ROW_FIELDS}, {TASK_ORDER} AS task_order, {LAST_POSTED} AS last_posted_at \
            FROM posts WHERE {filter}{more} ORDER BY {order} LIMIT {max}"
    )
}

pub fn build_count_query(search: &PostSearch) -> String {
    let filter = build_filter(search);
    format!(
        "SELECT count(!due_at AND !{HAS_POSTED} AND state != 'failed') AS ready, \
            count(!due_at AND !{HAS_POSTED} AND state = 'failed') AS failed, count(!!due_at) AS planned, \
            count(!due_at AND {HAS_POSTED}) AS went_out FROM posts WHERE {filter} GROUP ALL"
    )
}
