use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealCreditRepository;
use crate::domain::plan_ask::{AskMail, PlanAsk, PlanAskRepository};
use crate::domain::port::Result;

const SAVE_ASK: &str = "UPSERT type::record('plan_asks', \
    [fn::find_account($ask.workspace_id), $ask.person_id]) SET \
    workspace_id = fn::find_account($ask.workspace_id), person_id = $ask.person_id, idea = $ask.idea, \
    asked_at = <datetime>$ask.asked_at, request = $ask.request, is_open = $ask.is_open RETURN NONE";
const FIND_ASK: &str = "SELECT * OMIT id FROM \
    type::record('plan_asks', [fn::find_account($workspace), $person])";
const FIND_IDEA: &str = "SELECT * OMIT id FROM plan_asks \
    WHERE workspace_id = fn::find_account($workspace) AND is_open = true AND type::is_string(idea) \
    ORDER BY asked_at DESC LIMIT 1";
const LIST_OPEN: &str = "SELECT * OMIT id FROM plan_asks \
    WHERE is_open = true AND asked_at > <datetime>$since ORDER BY asked_at LIMIT 200";
const CLOSE_ASK: &str = "RETURN array::len((UPDATE \
    type::record('plan_asks', [$workspace, $person]) SET is_open = false \
    WHERE is_open = true AND asked_at = <datetime>$asked_at RETURN person_id))";
const TAKE_MAIL: &str = "RETURN {
    LET $row = type::record('ask_mails', $workspace);
    LET $old = (SELECT day FROM ONLY $row);
    IF $old.day = $mail.day { RETURN 0; };
    UPSERT $row SET person_id = $mail.person_id, day = $mail.day,
        sent_at = <datetime>$mail.sent_at RETURN NONE;
    RETURN 1;
}";

#[async_trait]
impl PlanAskRepository for SurrealCreditRepository {
    async fn save_ask(&self, ask: &PlanAsk) -> Result<()> {
        self.store.run(SAVE_ASK, json!({ "ask": ask })).await
    }

    async fn find_ask(&self, workspace_id: Uuid, person_id: Uuid) -> Result<Option<PlanAsk>> {
        let vars = json!({ "workspace": workspace_id, "person": person_id });
        self.store.find_row(FIND_ASK, vars).await
    }

    async fn find_last_idea(&self, workspace_id: Uuid) -> Result<Option<PlanAsk>> {
        let vars = json!({ "workspace": workspace_id });
        self.store.find_row(FIND_IDEA, vars).await
    }

    async fn list_open_asks(&self, since: DateTime<Utc>) -> Result<Vec<PlanAsk>> {
        let vars = json!({ "since": since });
        self.store.load_rows(LIST_OPEN, vars).await
    }

    async fn try_close_ask(&self, ask: &PlanAsk) -> Result<bool> {
        let vars = json!({
            "workspace": ask.workspace_id, "person": ask.person_id, "asked_at": ask.asked_at,
        });
        Ok(self.store.load_count(CLOSE_ASK, vars).await? == 1)
    }

    async fn try_take_mail(&self, workspace_id: Uuid, mail: &AskMail) -> Result<bool> {
        let vars = json!({ "workspace": workspace_id, "mail": mail });
        let taken = try_conflict_again(|| self.store.load_count(TAKE_MAIL, vars.clone())).await?;
        Ok(taken == 1)
    }

    async fn find_mail(&self, workspace_id: Uuid) -> Result<Option<AskMail>> {
        let query = "SELECT * OMIT id FROM type::record('ask_mails', $workspace)";
        let vars = json!({ "workspace": workspace_id });
        self.store.find_row(query, vars).await
    }

    async fn delete_mail(&self, workspace_id: Uuid) -> Result<()> {
        let query = "DELETE type::record('ask_mails', $workspace) RETURN NONE";
        let vars = json!({ "workspace": workspace_id });
        self.store.run(query, vars).await
    }
}
