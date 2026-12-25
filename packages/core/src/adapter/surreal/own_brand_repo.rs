use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::tenant_repo::build_api_key;
use super::SurrealAccountRepository;
use crate::domain::own_brand::{BrandOwner, OwnBrandRepository};
use crate::domain::port::Result;

const LIST_BRANDS: &str = "RETURN (SELECT tenant_id, created_at FROM memberships \
    WHERE person_id = $person_id AND !removed_at ORDER BY created_at).tenant_id";
const LIST_ACCOUNT: &str = "RETURN { \
    LET $account = fn::find_account($workspace_id); \
    LET $first = type::record('tenants', <uuid>$account); \
    LET $rows = (SELECT id, created_at FROM tenants \
        WHERE account_id = $account AND !removed_at ORDER BY created_at); \
    LET $start = IF $first.removed_at { [] } ELSE { [$account] }; \
    RETURN array::concat($start, $rows.map(|$row: any| <string>record::id($row.id))); }";
const CREATE_BRAND: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $row = type::record('tenants', <uuid>$account);
    LET $owner = (SELECT * FROM ONLY $row);
    LET $role = (SELECT VALUE role FROM memberships WHERE person_id = $person_id
        AND tenant_id = $workspace_id AND !removed_at)[0];
    IF $role != 'owner' OR fn::count_brands($account) >= $max { RETURN []; };
    UPDATE $row SET brand_turns = (brand_turns ?? 0) + 1 RETURN NONE;
    CREATE type::record('tenants', <uuid>$id) SET account_id = $account, api_key = $api_key,
        email = string::concat($owner.email, ' ', $id), plan = $owner.plan,
        active = $owner.active, rate_limit_rpm = $owner.rate_limit_rpm,
        concurrent_limit = $owner.concurrent_limit, webhook_url = NULL,
        created_at = time::now() RETURN NONE;
    FOR $one IN (SELECT person_id, role FROM memberships WHERE tenant_id = $workspace_id) {
        CREATE type::record('memberships', rand::uuid::v4()) SET tenant_id = $id,
            person_id = $one.person_id, role = $one.role, created_at = time::now() RETURN NONE;
    };
    RETURN [$id];
}";
const OPEN_BRAND: &str = "RETURN {
    LET $visit = (SELECT id, person_id FROM sessions
        WHERE token_hash = $token_hash AND expires_at > time::now() LIMIT 1)[0];
    LET $joined = (SELECT VALUE id FROM memberships
        WHERE person_id = $visit.person_id AND tenant_id = $workspace_id AND !removed_at);
    IF !$visit OR array::len($joined) = 0 { RETURN 0; };
    UPDATE $visit.id SET tenant_id = $workspace_id RETURN NONE;
    UPDATE type::record('people', <uuid>$visit.person_id) SET last_tenant_id = $workspace_id,
        last_opened_at = time::now() RETURN NONE;
    RETURN 1;
}";
const FIND_OPEN_TIME: &str =
    "SELECT VALUE last_opened_at FROM type::record('people', <uuid>$person_id) \
    WHERE last_opened_at";
const FIND_POST_BRAND: &str =
    "SELECT VALUE workspace_id FROM type::record('posts', <uuid>$post_id) \
    WHERE workspace_id IN (SELECT VALUE tenant_id FROM memberships \
        WHERE person_id = $person_id AND !removed_at)";

#[async_trait]
impl OwnBrandRepository for SurrealAccountRepository {
    async fn list_own_brands(&self, person_id: Uuid) -> Result<Vec<Uuid>> {
        let vars = json!({ "person_id": person_id });
        self.store.load_rows(LIST_BRANDS, vars).await
    }

    async fn list_account_brands(&self, workspace_id: Uuid) -> Result<Vec<Uuid>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_ACCOUNT, vars).await
    }

    async fn create_own_brand(&self, owner: BrandOwner, max: i64) -> Result<Option<Uuid>> {
        let vars = json!({
            "person_id": owner.person_id,
            "workspace_id": owner.workspace_id,
            "max": max,
            "id": Uuid::new_v4(),
            "api_key": build_api_key(),
        });
        let created: Vec<Uuid> =
            try_conflict_again(|| self.store.load_rows(CREATE_BRAND, vars.clone())).await?;
        Ok(created.into_iter().next())
    }

    async fn open_own_brand(&self, token_hash: &str, workspace_id: Uuid) -> Result<bool> {
        let vars = json!({ "token_hash": token_hash, "workspace_id": workspace_id });
        Ok(self.store.load_count(OPEN_BRAND, vars).await? == 1)
    }

    async fn find_open_time(&self, person_id: Uuid) -> Result<Option<DateTime<Utc>>> {
        let vars = json!({ "person_id": person_id });
        let found: Vec<DateTime<Utc>> = self.store.load_rows(FIND_OPEN_TIME, vars).await?;
        Ok(found.into_iter().next())
    }

    async fn find_post_brand(&self, person_id: Uuid, post_id: Uuid) -> Result<Option<Uuid>> {
        let vars = json!({ "person_id": person_id, "post_id": post_id });
        let found: Vec<Uuid> = self.store.load_rows(FIND_POST_BRAND, vars).await?;
        Ok(found.into_iter().next())
    }
}
