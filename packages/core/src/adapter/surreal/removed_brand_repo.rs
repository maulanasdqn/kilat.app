use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::own_brand::BrandOwner;
use crate::domain::port::Result;
use crate::domain::removed_brand::{
    find_oldest_removal, RemovedBrand, RemovedBrandRepository, RestoreResult, RestoreRules,
};

const LIST_REMOVED: &str = "SELECT tenant_id AS id, removed_at FROM memberships \
    WHERE person_id = $person_id AND role = 'owner' AND removed_at > <datetime>$oldest \
    ORDER BY removed_at DESC";
const REMOVE_BRAND: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $own = (SELECT tenant_id, role, created_at FROM memberships
        WHERE person_id = $person_id AND !removed_at ORDER BY created_at);
    LET $role = $own[WHERE tenant_id = $workspace_id][0].role;
    LET $next = $own[WHERE tenant_id != $workspace_id][0].tenant_id;
    IF $role != 'owner' OR !$next { RETURN 0; };
    UPDATE type::record('tenants', <uuid>$account) SET brand_turns = (brand_turns ?? 0) + 1
        RETURN NONE;
    UPDATE type::record('tenants', <uuid>$workspace_id) SET removed_at = <datetime>$now
        RETURN NONE;
    UPDATE memberships SET removed_at = <datetime>$now WHERE tenant_id = $workspace_id
        RETURN NONE;
    UPDATE sessions SET tenant_id = $next WHERE tenant_id = $workspace_id RETURN NONE;
    RETURN 1;
}";
const RESTORE_BRAND: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $removed_at = (SELECT VALUE removed_at FROM memberships WHERE person_id = $person_id
        AND tenant_id = $workspace_id AND role = 'owner')[0];
    IF !$removed_at OR $removed_at <= <datetime>$oldest { RETURN ['missing']; };
    IF fn::count_brands($account) >= $max { RETURN ['full']; };
    UPDATE type::record('tenants', <uuid>$account) SET brand_turns = (brand_turns ?? 0) + 1
        RETURN NONE;
    UPDATE posts SET plan = NONE, due_at = NONE,
        delivery = IF delivery.draft_id { { tries: 0, draft_id: delivery.draft_id } }
        WHERE workspace_id = $workspace_id AND !is_deleted AND due_at <= <datetime>$now
        AND !delivery.problem
        AND (due_at > $removed_at OR array::len(plan.auto_places ?? []) > 0) RETURN NONE;
    UPDATE type::record('tenants', <uuid>$workspace_id) SET removed_at = NONE RETURN NONE;
    UPDATE memberships SET removed_at = NONE WHERE tenant_id = $workspace_id RETURN NONE;
    RETURN ['restored'];
}";

#[async_trait]
impl RemovedBrandRepository for SurrealAccountRepository {
    async fn list_removed_brands(
        &self,
        person_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<RemovedBrand>> {
        let vars = json!({ "person_id": person_id, "oldest": find_oldest_removal(now) });
        self.store.load_rows(LIST_REMOVED, vars).await
    }

    async fn remove_own_brand(&self, owner: BrandOwner, now: DateTime<Utc>) -> Result<bool> {
        let vars = json!({
            "person_id": owner.person_id, "workspace_id": owner.workspace_id, "now": now,
        });
        let count =
            try_conflict_again(|| self.store.load_count(REMOVE_BRAND, vars.clone())).await?;
        Ok(count == 1)
    }

    async fn restore_own_brand(
        &self,
        owner: BrandOwner,
        rules: RestoreRules,
    ) -> Result<RestoreResult> {
        let vars = json!({
            "person_id": owner.person_id,
            "workspace_id": owner.workspace_id,
            "max": rules.max,
            "now": rules.now,
            "oldest": find_oldest_removal(rules.now),
        });
        let found: Vec<RestoreResult> =
            try_conflict_again(|| self.store.load_rows(RESTORE_BRAND, vars.clone())).await?;
        Ok(found.into_iter().next().unwrap_or(RestoreResult::Missing))
    }
}
