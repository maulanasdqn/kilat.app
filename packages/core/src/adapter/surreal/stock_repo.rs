use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;

use super::super::{SurrealPostRepository, ROW_FIELDS};
use crate::domain::port::Result;
use crate::domain::post_plan::OwnedPost;
use crate::domain::post_stock::StockRepository;

const TAKE_LOOKS: &str = "UPDATE (SELECT VALUE id FROM posts \
    WHERE stock_stop.step IN ['open', 'wait'] AND (due_at OR stock_stop.step = 'wait') \
    AND <datetime>stock_stop.looked_at <= <datetime>$before \
    AND !is_deleted AND !fn::is_closed(workspace_id)) SET stock_stop.looked_at = $now \
    WHERE <datetime>stock_stop.looked_at <= <datetime>$before";

#[async_trait]
impl StockRepository for SurrealPostRepository {
    async fn take_stock_looks(
        &self,
        (before, now): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Vec<OwnedPost>> {
        let query = format!("{TAKE_LOOKS} RETURN {ROW_FIELDS}");
        let vars = json!({ "before": before, "now": now });
        self.store.load_rows(&query, vars).await
    }
}
