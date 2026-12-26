use async_trait::async_trait;
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use super::retry::run_with_retries;
use super::tenant_repo::build_api_key;
use super::SurrealAccountRepository;
use crate::domain::account::{AccountDraft, Person};
use crate::domain::port::Result;
use crate::domain::removed_brand::find_oldest_removal;
use crate::domain::team::{
    list_each_once, InviteDraft, InviteEnd, OpenInvite, TeamInvite, TeamPerson, TeamRepository,
};

const LIST_PEOPLE: &str = "SELECT person_id AS id, role, created_at, \
    type::record('people', <uuid>person_id).email AS email FROM memberships \
    WHERE tenant_id IN fn::list_account($workspace_id) AND !removed_at ORDER BY created_at";
const LIST_INVITES: &str = "SELECT record::id(id) AS id, email, created_at FROM team_invites \
    WHERE account_id = fn::find_account($workspace_id) AND expires_at > time::now() \
    ORDER BY created_at";
const SAVE_INVITE: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $people = array::distinct((SELECT VALUE person_id FROM memberships
        WHERE tenant_id IN fn::list_account($workspace_id) AND !removed_at));
    LET $known = (SELECT VALUE <string>record::id(id) FROM people WHERE email = $email)[0];
    LET $guest = (SELECT VALUE id FROM yes_guests WHERE email = $email
        AND workspace_id IN fn::list_account($workspace_id))[0];
    IF $guest OR ($known AND $known IN $people) { RETURN ['known']; };
    LET $others = (SELECT VALUE id FROM team_invites WHERE account_id = $account
        AND email != $email AND expires_at > time::now());
    IF array::len($people) + array::len($others) >= $max { RETURN ['full']; };
    UPDATE type::record('tenants', <uuid>$account) SET team_turns = (team_turns ?? 0) + 1
        RETURN NONE;
    DELETE team_invites WHERE expires_at <= time::now()
        OR (account_id = $account AND email = $email) RETURN NONE;
    CREATE type::record('team_invites', <uuid>$id) SET account_id = $account, email = $email,
        sender_id = $sender_id, token_hash = $token_hash, expires_at = <datetime>$expires_at,
        created_at = time::now() RETURN NONE;
    RETURN ['saved'];
}";
const FIND_INVITE: &str = "SELECT account_id AS workspace_id, email, \
    type::record('people', <uuid>sender_id).email AS sender_email FROM team_invites \
    WHERE token_hash = $token_hash AND expires_at > time::now()";
const USE_INVITE: &str = "RETURN {
    LET $email = (SELECT VALUE email FROM type::record('people', <uuid>$person_id))[0];
    LET $brand = fn::use_invite($token_hash, $person_id, $email);
    RETURN IF $brand { [$brand] } ELSE { [] };
}";
const FIND_USED_INVITE: &str = "RETURN {
    LET $account = (SELECT VALUE account_id FROM used_invites WHERE token_hash = $token_hash
        AND person_id = $person_id AND expires_at > time::now())[0];
    LET $brands = IF $account { fn::list_account($account) } ELSE { [] };
    LET $own = (SELECT VALUE tenant_id FROM memberships WHERE person_id = $person_id
        AND tenant_id IN $brands AND !removed_at);
    RETURN array::slice($brands.filter(|$brand: any| $brand IN $own), 0, 1);
}";
const CREATE_MEMBER: &str = "RETURN {
    LET $email = (SELECT VALUE email FROM team_invites
        WHERE token_hash = $token_hash AND expires_at > time::now())[0];
    IF !$email { RETURN []; };
    LET $gone = (SELECT VALUE id FROM people
        WHERE email = $email AND left_at AND left_at <= <datetime>$oldest)[0];
    IF $gone {
        UPDATE tenants SET email = string::concat('left ', <string>record::id(id))
            WHERE email = $email RETURN NONE;
        UPDATE $gone SET email = string::concat('left ', <string>record::id(id)) RETURN NONE;
    };
    LET $person = CREATE ONLY type::record('people', <uuid>$id) SET email = $email,
        password_hash = $password_hash, created_at = time::now();
    IF !fn::use_invite($token_hash, $id, $email) { THROW 'The invite has no brand.'; };
    RETURN SELECT *, record::id(id) AS id FROM $person.id;
}";
const REMOVE_PERSON: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $brands = array::concat([$account], (SELECT VALUE <string>record::id(id) FROM tenants
        WHERE account_id = $account));
    LET $roles = (SELECT VALUE role FROM memberships WHERE person_id = $person_id
        AND tenant_id IN $brands);
    IF array::len($roles) = 0 OR 'owner' IN $roles { RETURN 0; };
    DELETE memberships WHERE person_id = $person_id AND tenant_id IN $brands RETURN NONE;
    LET $next = (SELECT tenant_id, created_at FROM memberships WHERE person_id = $person_id
        AND !removed_at ORDER BY created_at LIMIT 1)[0].tenant_id;
    IF !$next {
        CREATE type::record('tenants', <uuid>$id) SET api_key = $api_key, plan = 'free',
            email = string::concat($person_id, ' ', $id),
            active = true, rate_limit_rpm = 10, concurrent_limit = 2, webhook_url = NULL,
            created_at = time::now() RETURN NONE;
        CREATE type::record('memberships', rand::uuid::v4()) SET person_id = $person_id,
            tenant_id = $id, role = 'owner', created_at = time::now() RETURN NONE;
    };
    UPDATE sessions SET tenant_id = $next ?? $id WHERE person_id = $person_id
        AND tenant_id IN $brands RETURN NONE;
    RETURN 1;
}";

#[async_trait]
impl TeamRepository for SurrealAccountRepository {
    async fn list_people(&self, workspace_id: Uuid) -> Result<Vec<TeamPerson>> {
        let vars = json!({ "workspace_id": workspace_id });
        let rows = self.store.load_rows(LIST_PEOPLE, vars).await?;
        Ok(list_each_once(rows))
    }

    async fn list_invites(&self, workspace_id: Uuid) -> Result<Vec<TeamInvite>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_INVITES, vars).await
    }

    async fn save_invite(&self, draft: &InviteDraft, max: i64) -> Result<InviteEnd> {
        let vars = json!({
            "id": draft.id,
            "workspace_id": draft.workspace_id,
            "sender_id": draft.sender_id,
            "email": draft.email,
            "token_hash": draft.token_hash,
            "expires_at": draft.expires_at,
            "max": max,
        });
        let ends: Vec<InviteEnd> =
            run_with_retries(|| self.store.load_rows(SAVE_INVITE, vars.clone())).await?;
        let end = ends.into_iter().next();
        end.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no end of an invite.").into())
    }

    async fn delete_invite(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let query = "DELETE type::record('team_invites', <uuid>$id) \
            WHERE account_id = fn::find_account($workspace_id) RETURN NONE";
        let vars = json!({ "workspace_id": workspace_id, "id": id });
        self.store.run(query, vars).await
    }

    async fn find_invite(&self, token_hash: &str) -> Result<Option<OpenInvite>> {
        let vars = json!({ "token_hash": token_hash });
        self.store.find_row(FIND_INVITE, vars).await
    }

    async fn use_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>> {
        let vars = json!({ "token_hash": token_hash, "person_id": person_id });
        let found: Vec<Uuid> =
            run_with_retries(|| self.store.load_rows(USE_INVITE, vars.clone())).await?;
        Ok(found.into_iter().next())
    }

    async fn find_used_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>> {
        let vars = json!({ "token_hash": token_hash, "person_id": person_id });
        let found: Vec<Uuid> = self.store.load_rows(FIND_USED_INVITE, vars).await?;
        Ok(found.into_iter().next())
    }

    async fn create_member(
        &self,
        token_hash: &str,
        draft: &AccountDraft,
    ) -> Result<Option<Person>> {
        let vars = json!({
            "id": Uuid::new_v4(),
            "token_hash": token_hash,
            "password_hash": draft.password_hash,
            "oldest": find_oldest_removal(Utc::now()),
        });
        self.store.find_row(CREATE_MEMBER, vars).await
    }

    async fn remove_person(&self, workspace_id: Uuid, person_id: Uuid) -> Result<bool> {
        let vars: Value = json!({
            "id": Uuid::new_v4(),
            "api_key": build_api_key(),
            "workspace_id": workspace_id,
            "person_id": person_id,
        });
        let count = run_with_retries(|| self.store.load_count(REMOVE_PERSON, vars.clone())).await?;
        Ok(count == 1)
    }
}
