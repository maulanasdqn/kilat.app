use serde_json::json;
use uuid::Uuid;

use super::SurrealMoveRepository;
use crate::domain::port::Result;

const TAKE_MAIL: &str = "RETURN {
    LET $row = type::record('move_mails', [$workspace, $person, $kind]);
    IF record::exists($row) { RETURN 0; };
    CREATE $row SET sent_at = time::now() RETURN NONE;
    RETURN 1;
}";

impl SurrealMoveRepository {
    pub async fn try_take_mail(&self, ids: (Uuid, Uuid), kind: &str) -> Result<bool> {
        let vars = json!({ "workspace": ids.0, "person": ids.1, "kind": kind });
        Ok(self.store.load_count(TAKE_MAIL, vars).await? == 1)
    }

    pub async fn delete_mail(&self, ids: (Uuid, Uuid), kind: &str) -> Result<()> {
        let query = "DELETE type::record('move_mails', [$workspace, $person, $kind]) RETURN NONE";
        let vars = json!({ "workspace": ids.0, "person": ids.1, "kind": kind });
        self.store.run(query, vars).await
    }
}
