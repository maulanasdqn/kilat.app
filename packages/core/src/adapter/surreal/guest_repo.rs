use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::port::Result;
use crate::domain::yes_guest::{
    GuestDraft, GuestEnd, GuestRepository, LinkReader, YesGuest, YesLink, YesLinkDraft,
};

const LIST_GUESTS: &str = "SELECT record::id(id) AS id, email, !!stopped_at AS is_stopped, \
    created_at FROM yes_guests WHERE workspace_id = $workspace_id ORDER BY created_at";
const SAVE_GUEST: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $people = (SELECT VALUE person_id FROM memberships
        WHERE tenant_id IN fn::list_account($workspace_id) AND !removed_at);
    LET $person = (SELECT VALUE <string>record::id(id) FROM people WHERE email = $email)[0];
    LET $invite = (SELECT VALUE id FROM team_invites WHERE account_id = $account
        AND email = $email AND expires_at > time::now())[0];
    LET $guests = (SELECT VALUE email FROM yes_guests WHERE workspace_id = $workspace_id);
    IF $invite OR $email IN $guests OR ($person AND $person IN $people) { RETURN ['known']; };
    IF array::len($guests) >= $max { RETURN ['full']; };
    UPDATE type::record('tenants', <uuid>$account) SET team_turns = (team_turns ?? 0) + 1
        RETURN NONE;
    CREATE type::record('yes_guests', <uuid>$id) SET workspace_id = $workspace_id,
        email = $email, sender_id = $sender_id, created_at = time::now() RETURN NONE;
    RETURN ['saved'];
}";
const DELETE_GUEST: &str = "RETURN {
    LET $gone = (DELETE type::record('yes_guests', <uuid>$id)
        WHERE workspace_id = $workspace_id RETURN BEFORE);
    IF array::len($gone) > 0 { DELETE yes_links WHERE guest_id = $id RETURN NONE; };
}";
const SAVE_STOP: &str = "UPDATE type::record('yes_guests', <uuid>$id) \
    SET stopped_at = IF $is_stopped { time::now() } ELSE { NONE } RETURN NONE";
const SAVE_LINK: &str = "RETURN {
    DELETE yes_links WHERE expires_at <= time::now() RETURN NONE;
    CREATE yes_links SET token_hash = $token_hash, workspace_id = $workspace_id,
        guest_id = $guest_id, person_id = $person_id, email = $email,
        expires_at = <datetime>$expires_at RETURN NONE;
}";
const FIND_LINK: &str = "RETURN {
    LET $link = (SELECT workspace_id, guest_id, person_id, email FROM yes_links
        WHERE token_hash = $token_hash AND expires_at > time::now())[0];
    IF !$link { RETURN []; };
    IF fn::is_closed($link.workspace_id) { RETURN []; };
    IF $link.guest_id {
        LET $guest = (SELECT VALUE id FROM type::record('yes_guests', <uuid>$link.guest_id))[0];
        RETURN IF $guest { [$link] } ELSE { [] };
    };
    LET $owner = (SELECT VALUE id FROM memberships WHERE person_id = $link.person_id
        AND tenant_id = $link.workspace_id AND role = 'owner' AND !removed_at)[0];
    LET $email = (SELECT VALUE email FROM type::record('people', <uuid>$link.person_id))[0];
    RETURN IF $owner AND $email = $link.email { [$link] } ELSE { [] };
}";

#[async_trait]
impl GuestRepository for SurrealAccountRepository {
    async fn list_guests(&self, workspace_id: Uuid) -> Result<Vec<YesGuest>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_GUESTS, vars).await
    }

    async fn save_guest(&self, draft: &GuestDraft, max: i64) -> Result<GuestEnd> {
        let vars = json!({
            "id": draft.id,
            "workspace_id": draft.workspace_id,
            "sender_id": draft.sender_id,
            "email": draft.email,
            "max": max,
        });
        let ends: Vec<GuestEnd> =
            try_conflict_again(|| self.store.load_rows(SAVE_GUEST, vars.clone())).await?;
        let end = ends.into_iter().next();
        end.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no end of a guest.").into())
    }

    async fn delete_guest(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "id": id });
        self.store.run(DELETE_GUEST, vars).await
    }

    async fn save_guest_stop(&self, id: Uuid, is_stopped: bool) -> Result<()> {
        let vars = json!({ "id": id, "is_stopped": is_stopped });
        self.store.run(SAVE_STOP, vars).await
    }

    async fn save_yes_link(&self, draft: &YesLinkDraft) -> Result<()> {
        let (guest_id, person_id) = match draft.reader {
            LinkReader::Guest(id) => (Some(id), None),
            LinkReader::Owner(id) => (None, Some(id)),
        };
        let vars = json!({
            "token_hash": draft.token_hash,
            "workspace_id": draft.workspace_id,
            "guest_id": guest_id,
            "person_id": person_id,
            "email": draft.email,
            "expires_at": draft.expires_at,
        });
        let save = || self.store.run(SAVE_LINK, vars.clone());
        try_conflict_again(save).await
    }

    async fn find_yes_link(&self, token_hash: &str) -> Result<Option<YesLink>> {
        let vars = json!({ "token_hash": token_hash });
        self.store.find_row(FIND_LINK, vars).await
    }
}
