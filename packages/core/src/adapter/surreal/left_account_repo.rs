use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::left_account::{LeavingAccount, LeftAccount, LeftAccountRepository};
use crate::domain::port::Result;
use crate::domain::removed_brand::find_oldest_removal;

const LOAD_LEAVING: &str = "RETURN {
    LET $own = fn::list_sole_brands($person_id);
    LET $kept = (SELECT VALUE tenant_id FROM memberships WHERE person_id = $person_id
        AND role = 'owner' AND !removed_at AND tenant_id NOT IN $own);
    LET $accounts = array::distinct($own.map(|$id: any| fn::find_account($id)));
    LET $others = (SELECT VALUE person_id FROM memberships
        WHERE tenant_id IN $own AND person_id != $person_id AND !removed_at);
    RETURN [{
        brand_ids: $own,
        account_ids: array::complement($accounts, $kept.map(|$id: any| fn::find_account($id))),
        other_people: array::len(array::distinct($others)),
    }];
}";
const HIDE: &str = "RETURN {
    LET $person = type::record('people', <uuid>$person_id);
    LET $known = (SELECT VALUE id FROM $person WHERE !left_at);
    IF array::len($known) = 0 { RETURN 0; };
    LET $own = fn::list_sole_brands($person_id);
    FOR $id IN $own {
        UPDATE type::record('tenants', <uuid>$id) SET removed_at = <datetime>$now,
            left_at = <datetime>$now RETURN NONE;
    };
    UPDATE memberships SET removed_at = <datetime>$now, left_at = <datetime>$now
        WHERE !removed_at AND (tenant_id IN $own OR person_id = $person_id) RETURN NONE;
    DELETE phones WHERE person_id = $person_id;
    DELETE sessions WHERE person_id = $person_id OR tenant_id IN $own;
    DELETE email_links WHERE person_id = $person_id;
    UPDATE $person SET left_at = <datetime>$now RETURN NONE;
    RETURN 1;
}";
const FIND_LEFT: &str = "RETURN {
    LET $visit = (SELECT VALUE person_id FROM sessions
        WHERE token_hash = $token_hash AND expires_at > time::now())[0];
    IF !$visit { RETURN []; };
    LET $left_at = (SELECT VALUE left_at FROM type::record('people', <uuid>$visit))[0];
    IF !$left_at OR $left_at <= <datetime>$oldest { RETURN []; };
    RETURN [{ person_id: $visit, left_at: $left_at,
        brand_ids: fn::list_left_brands($visit, $left_at) }];
}";
const RESTORE: &str = "RETURN {
    LET $person = type::record('people', <uuid>$person_id);
    LET $left_at = (SELECT VALUE left_at FROM $person)[0];
    IF !$left_at OR $left_at <= <datetime>$oldest { RETURN 0; };
    LET $own = fn::list_left_brands($person_id, $left_at);
    FOR $id IN $own {
        fn::stop_late_plans($id, $left_at, <datetime>$now);
        UPDATE type::record('tenants', <uuid>$id) SET removed_at = NONE, left_at = NONE
            RETURN NONE;
    };
    UPDATE memberships SET removed_at = NONE, left_at = NONE
        WHERE left_at = $left_at AND (tenant_id IN $own OR person_id = $person_id) RETURN NONE;
    LET $open = (SELECT tenant_id, created_at FROM memberships
        WHERE person_id = $person_id AND !removed_at ORDER BY created_at).tenant_id;
    LET $last = (SELECT VALUE last_tenant_id FROM $person)[0];
    UPDATE sessions SET tenant_id = IF $last IN $open { $last } ELSE { $open[0] }
        WHERE person_id = $person_id RETURN NONE;
    UPDATE $person SET left_at = NONE RETURN NONE;
    RETURN 1;
}";

#[async_trait]
impl LeftAccountRepository for SurrealAccountRepository {
    async fn load_leaving(&self, person_id: Uuid) -> Result<LeavingAccount> {
        let vars = json!({ "person_id": person_id });
        let rows: Vec<LeavingAccount> = self.store.load_rows(LOAD_LEAVING, vars).await?;
        Ok(rows.into_iter().next().unwrap_or_default())
    }

    async fn hide_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        let vars = json!({ "person_id": person_id, "now": now });
        let count = try_conflict_again(|| self.store.load_count(HIDE, vars.clone())).await?;
        Ok(count == 1)
    }

    async fn find_left(&self, token_hash: &str, now: DateTime<Utc>) -> Result<Option<LeftAccount>> {
        let vars = json!({ "token_hash": token_hash, "oldest": find_oldest_removal(now) });
        let rows: Vec<LeftAccount> = self.store.load_rows(FIND_LEFT, vars).await?;
        Ok(rows.into_iter().next())
    }

    async fn restore_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        let vars = json!({
            "person_id": person_id, "now": now, "oldest": find_oldest_removal(now),
        });
        let count = try_conflict_again(|| self.store.load_count(RESTORE, vars.clone())).await?;
        Ok(count == 1)
    }
}
