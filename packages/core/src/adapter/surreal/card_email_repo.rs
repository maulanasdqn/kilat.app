use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::{build_missing_error, SurrealFolderRepository};
use crate::adapter::surreal::retry::run_with_retries;
use crate::domain::card_email::{
    build_address_key, AddressBook, CardEmail, CardEmailRepository, EmailStart, MOST_EMAILS,
    MOST_FIRST_EMAILS,
};
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;

const FIND_EMAIL: &str = "SELECT * OMIT id FROM card_emails WHERE card_id = $card_id \
    ORDER BY turn DESC LIMIT 1";
const START_EMAIL: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $row = type::record('card_emails', [$email.card_id, $email.turn]);
    LET $old = (SELECT * FROM ONLY $row);
    LET $no = (SELECT VALUE id FROM type::record('closed_addresses', [$account, $key]));
    LET $sent = (SELECT VALUE id FROM card_emails WHERE account_id = $account
        AND address_key = $key AND sent_at);
    IF $old.sent_at OR count($no) > 0 OR count($sent) >= $most_emails { RETURN ['closed']; };
    IF $old.state = 'writing' AND $old.started_at > time::now() - 3m { RETURN ['running']; };
    LET $firsts = (SELECT VALUE id FROM card_emails WHERE account_id = $account AND turn = 1
        AND started_at > time::now() - 1d AND state IN ['writing', 'ready'] AND id != $row);
    IF $email.turn = 1 AND count($firsts) >= $most_firsts { RETURN ['full']; };
    UPSERT type::record('email_turns', <string>$account) SET turns = (turns ?? 0) + 1 RETURN NONE;
    UPSERT $row CONTENT object::extend($email, { account_id: $account, address_key: $key,
        started_at: <datetime>$email.started_at }) RETURN NONE;
    RETURN ['started'];
}";
const SAVE_EMAIL: &str = "UPDATE type::record('card_emails', [$email.card_id, $email.turn]) \
    MERGE object::extend($email, { started_at: <datetime>$email.started_at }) \
    WHERE !sent_at RETURN NONE";
const SAVE_SENT: &str = "RETURN array::len((UPDATE \
    type::record('card_emails', [$card_id, $turn]) SET sent_at = time::now() \
    WHERE state = 'ready' AND !sent_at RETURN AFTER))";
const LOAD_ADDRESS: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $sent = (SELECT VALUE id FROM card_emails WHERE account_id = $account
        AND address_key = $key AND sent_at);
    LET $no = (SELECT VALUE id FROM type::record('closed_addresses', [$account, $key]));
    RETURN [{ sent_count: count($sent), has_no: count($no) > 0 }];
}";
const SAVE_NO: &str = "LET $account = fn::find_account($workspace_id); \
    UPSERT type::record('closed_addresses', [$account, $key]) SET account_id = $account, \
        company = $company, project_id = $project_id, card_id = $card_id, \
        created_at = created_at ?? time::now() RETURN NONE; \
    DELETE card_emails WHERE account_id = $account AND address_key = $key AND !sent_at \
        RETURN NONE;";
const FIND_POSTAL: &str = "SELECT VALUE postal_address \
    FROM type::record('brands', <string>$workspace_id) WHERE postal_address";
const SAVE_POSTAL: &str = "UPSERT type::record('brands', <string>$workspace_id) SET \
    postal_address = $address, created_at = created_at ?? time::now()";

#[async_trait]
impl CardEmailRepository for SurrealFolderRepository {
    async fn find_email(&self, card_id: Uuid) -> Result<Option<CardEmail>> {
        let vars = json!({ "card_id": card_id });
        self.store.find_row(FIND_EMAIL, vars).await
    }

    async fn start_email(&self, workspace_id: Uuid, email: &CardEmail) -> Result<EmailStart> {
        let vars = json!({
            "workspace_id": workspace_id,
            "email": email,
            "key": build_address_key(&email.address),
            "most_emails": MOST_EMAILS,
            "most_firsts": MOST_FIRST_EMAILS,
        });
        let rows = run_with_retries(|| self.store.load_rows(START_EMAIL, vars.clone())).await?;
        rows.into_iter()
            .next()
            .ok_or_else(|| build_missing_error("email"))
    }

    async fn save_email(&self, email: &CardEmail) -> Result<()> {
        self.store.run(SAVE_EMAIL, json!({ "email": email })).await
    }

    async fn save_sent(&self, (card_id, turn): (Uuid, i64)) -> Result<bool> {
        let vars = json!({ "card_id": card_id, "turn": turn });
        self.run_turn(SAVE_SENT, vars).await
    }

    async fn load_address(&self, workspace_id: Uuid, address: &str) -> Result<AddressBook> {
        let vars = json!({ "workspace_id": workspace_id, "key": build_address_key(address) });
        let found = self.store.find_row(LOAD_ADDRESS, vars).await?;
        Ok(found.unwrap_or_default())
    }

    async fn save_no(&self, workspace_id: Uuid, card: &ProjectCard) -> Result<()> {
        let vars = json!({
            "workspace_id": workspace_id,
            "key": build_address_key(&card.fields.email),
            "company": card.fields.title,
            "project_id": card.project_id,
            "card_id": card.id,
        });
        run_with_retries(|| self.store.run(SAVE_NO, vars.clone())).await
    }

    async fn find_postal_address(&self, workspace_id: Uuid) -> Result<Option<String>> {
        let vars = json!({ "workspace_id": workspace_id });
        let rows: Vec<String> = self.store.load_rows(FIND_POSTAL, vars).await?;
        Ok(rows.into_iter().next())
    }

    async fn save_postal_address(&self, workspace_id: Uuid, address: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "address": address });
        run_with_retries(|| self.store.run(SAVE_POSTAL, vars.clone())).await
    }
}
