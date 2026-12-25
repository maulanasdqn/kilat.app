use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealAccountRepository;
use crate::domain::email_change::{EmailChangeRepository, NewEmailDraft, SavedEmail};
use crate::domain::port::Result;

const SAVE_NEW_EMAIL: &str = "RETURN {
    DELETE email_links WHERE expires_at < time::now()
        OR (person_id = $person_id AND kind = 'change');
    CREATE type::record('email_links', rand::uuid::v4()) SET person_id = $person_id,
        kind = 'change', email = $email, token_hash = $token_hash,
        expires_at = <datetime>$expires_at RETURN NONE;
    RETURN NONE;
}";
const USE_NEW_EMAIL: &str = "RETURN {
    LET $link = (SELECT email FROM email_links WHERE token_hash = $token_hash
        AND kind = 'change' AND person_id = $person_id AND expires_at > time::now())[0];
    IF !$link { RETURN []; };
    LET $person = type::record('people', <uuid>$person_id);
    LET $old = (SELECT VALUE email FROM ONLY $person);
    LET $account = (SELECT VALUE <string>record::id(id) FROM tenants WHERE email = $old)[0];
    UPDATE tenants SET email = $link.email WHERE email = $old RETURN NONE;
    UPDATE tenants SET email = string::concat($link.email, ' ', <string>record::id(id))
        WHERE $account AND account_id = $account RETURN NONE;
    UPDATE $person SET email = $link.email, confirmed_at = time::now() RETURN NONE;
    DELETE email_links WHERE person_id = $person_id;
    RETURN [{ old_email: $old, email: $link.email, account_id: $account }];
}";

#[async_trait]
impl EmailChangeRepository for SurrealAccountRepository {
    async fn save_new_email(&self, draft: &NewEmailDraft) -> Result<()> {
        let vars = json!({
            "person_id": draft.person_id,
            "email": draft.email,
            "token_hash": draft.token_hash,
            "expires_at": draft.expires_at,
        });
        self.store.run(SAVE_NEW_EMAIL, vars).await
    }

    async fn use_new_email(&self, person_id: Uuid, token_hash: &str) -> Result<Option<SavedEmail>> {
        let vars = json!({ "person_id": person_id, "token_hash": token_hash });
        let saved: Vec<SavedEmail> = self.store.load_rows(USE_NEW_EMAIL, vars).await?;
        Ok(saved.into_iter().next())
    }
}
