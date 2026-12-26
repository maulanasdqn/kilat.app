use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::{validate_found, SurrealStore, ROW_FIELDS};
use crate::domain::account::{
    AccountDraft, EmailLinkDraft, EmailLinkKind, Person, SessionDraft, SignedIn,
};
use crate::domain::account_port::AccountRepository;
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::removed_brand::find_oldest_removal;

const CREATE_ACCOUNT: &str = "{ \
    LET $gone = (SELECT VALUE id FROM people \
        WHERE email = $email AND left_at AND left_at <= <datetime>$oldest)[0]; \
    IF $gone { \
        UPDATE tenants SET email = string::concat('left ', <string>record::id(id)) \
            WHERE email = $email RETURN NONE; \
        UPDATE $gone SET email = string::concat('left ', <string>record::id(id)) RETURN NONE; \
    }; \
    LET $tenant = CREATE ONLY type::record('tenants', rand::uuid::v4()) SET email = $email, \
        api_key = $api_key, plan = 'free', active = true, rate_limit_rpm = 10, \
        concurrent_limit = 2, webhook_url = NULL, created_at = time::now(); \
    LET $person = CREATE ONLY type::record('people', rand::uuid::v4()) SET email = $email, \
        password_hash = $password_hash, created_at = time::now(); \
    CREATE type::record('memberships', rand::uuid::v4()) SET \
        person_id = <string>record::id($person.id), role = 'owner', \
        tenant_id = <string>record::id($tenant.id), created_at = time::now(); \
    RETURN SELECT *, record::id(id) AS id FROM ONLY $person.id; \
    }";

const SAVE_SESSION: &str = "DELETE sessions WHERE expires_at < time::now(); \
    UPDATE type::record('people', <uuid>$person_id) SET is_unopened = false \
        WHERE is_unopened RETURN NONE; \
    CREATE type::record('sessions', rand::uuid::v4()) SET person_id = $person_id, \
        tenant_id = (SELECT VALUE tenant_id FROM memberships WHERE person_id = $person_id \
                AND tenant_id = type::record('people', <uuid>$person_id).last_tenant_id \
                AND !removed_at)[0] \
            ?? (SELECT tenant_id, created_at FROM memberships \
                WHERE person_id = $person_id AND !removed_at \
                ORDER BY created_at LIMIT 1)[0].tenant_id, \
        token_hash = $token_hash, expires_at = <datetime>$expires_at, \
        created_at = time::now() RETURN NONE;";

const FIND_SESSION: &str = "LET $found = (SELECT person_id, tenant_id FROM sessions \
        WHERE token_hash = $token_hash AND expires_at > time::now() LIMIT 1)[0]; \
    LET $role = (SELECT VALUE role FROM memberships WHERE person_id = $found.person_id \
        AND tenant_id = $found.tenant_id AND !removed_at)[0]; \
    RETURN IF $role THEN { \
        person: (SELECT *, record::id(id) AS id \
            FROM ONLY type::record('people', <uuid>$found.person_id)), \
        tenant: (SELECT *, record::id(id) AS id \
            FROM ONLY type::record('tenants', <uuid>$found.tenant_id)), \
        role: $role \
        } ELSE { NONE } END;";

const UPDATE_SESSION: &str = "UPDATE sessions SET expires_at = <datetime>$expires_at \
    WHERE token_hash = $token_hash AND expires_at > time::now() \
    AND expires_at < <datetime>$expires_at - 1d RETURN VALUE token_hash";

const SAVE_PASSWORD: &str = "{ \
    LET $saved = UPDATE type::record('people', <uuid>$id) \
        SET password_hash = $password_hash RETURN VALUE record::id(id); \
    DELETE sessions WHERE person_id = $id; \
    DELETE email_links WHERE person_id = $id AND kind IN ['reset', 'change']; \
    RETURN $saved; \
    }";

const SAVE_CONFIRMATION: &str = "UPDATE type::record('people', <uuid>$id) \
    SET confirmed_at = confirmed_at ?? time::now() RETURN VALUE record::id(id)";

const SAVE_EMAIL: &str = "{ \
    LET $person = type::record('people', <uuid>$id); \
    LET $old = (SELECT VALUE email FROM $person WHERE !confirmed_at)[0]; \
    UPDATE tenants SET email = $email WHERE $old AND email = $old; \
    UPDATE $person SET email = $email WHERE !confirmed_at; \
    DELETE email_links WHERE person_id = $id; \
    RETURN SELECT *, record::id(id) AS id FROM ONLY $person; \
    }";

const SAVE_EMAIL_LINK: &str = "DELETE email_links WHERE expires_at < time::now(); \
    CREATE type::record('email_links', rand::uuid::v4()) SET person_id = $person_id, \
        kind = $kind, token_hash = $token_hash, expires_at = <datetime>$expires_at \
        RETURN NONE;";

const TAKE_EMAIL_LINK: &str = "DELETE email_links WHERE token_hash = $token_hash \
    AND kind = $kind AND expires_at > time::now() RETURN BEFORE";

#[derive(Deserialize)]
struct LinkOwner {
    person_id: Uuid,
}

pub struct SurrealAccountRepository {
    pub(super) store: SurrealStore,
}

impl SurrealAccountRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl AccountRepository for SurrealAccountRepository {
    async fn create_account(&self, draft: &AccountDraft) -> Result<Person> {
        let vars = json!({
            "email": draft.email,
            "password_hash": draft.password_hash,
            "api_key": super::tenant_repo::build_api_key(),
            "oldest": find_oldest_removal(Utc::now()),
        });
        let created = self.store.find_row(CREATE_ACCOUNT, vars).await?;
        created.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no person row.").into())
    }

    async fn find_person(&self, email: &str) -> Result<Option<Person>> {
        let query = format!("SELECT {ROW_FIELDS} FROM people WHERE email = $email LIMIT 1");
        self.store.find_row(&query, json!({ "email": email })).await
    }

    async fn save_session(&self, draft: &SessionDraft) -> Result<()> {
        let vars = json!({
            "person_id": draft.person_id,
            "token_hash": draft.token_hash,
            "expires_at": draft.expires_at,
        });
        self.store.run(SAVE_SESSION, vars).await
    }

    async fn find_session(&self, token_hash: &str) -> Result<Option<SignedIn>> {
        self.store
            .find_row(FIND_SESSION, json!({ "token_hash": token_hash }))
            .await
    }

    async fn update_session(&self, token_hash: &str, expires_at: DateTime<Utc>) -> Result<bool> {
        let vars = json!({ "token_hash": token_hash, "expires_at": expires_at });
        let saved: Vec<String> = self.store.load_rows(UPDATE_SESSION, vars).await?;
        Ok(!saved.is_empty())
    }

    async fn delete_session(&self, token_hash: &str) -> Result<()> {
        let query = "DELETE sessions WHERE token_hash = $token_hash; \
            DELETE phones WHERE session = $token_hash";
        self.store
            .run(query, json!({ "token_hash": token_hash }))
            .await
    }

    async fn save_password(&self, person_id: Uuid, password_hash: &str) -> Result<()> {
        let vars = json!({ "id": person_id, "password_hash": password_hash });
        let saved: Vec<Uuid> = self.store.load_rows(SAVE_PASSWORD, vars).await?;
        validate_found(saved.len(), "person", person_id)
    }

    async fn save_confirmation(&self, person_id: Uuid) -> Result<()> {
        let vars = json!({ "id": person_id });
        let saved: Vec<Uuid> = self.store.load_rows(SAVE_CONFIRMATION, vars).await?;
        validate_found(saved.len(), "person", person_id)
    }

    async fn save_email(&self, person_id: Uuid, email: &str) -> Result<Person> {
        let vars = json!({ "id": person_id, "email": email });
        let saved = self.store.find_row(SAVE_EMAIL, vars).await?;
        saved.ok_or_else(|| DomainError::NotFound(format!("person {person_id}")))
    }

    async fn save_email_link(&self, draft: &EmailLinkDraft) -> Result<()> {
        let vars = json!({
            "person_id": draft.person_id,
            "kind": draft.kind,
            "token_hash": draft.token_hash,
            "expires_at": draft.expires_at,
        });
        self.store.run(SAVE_EMAIL_LINK, vars).await
    }

    async fn take_email_link(&self, kind: EmailLinkKind, token_hash: &str) -> Result<Option<Uuid>> {
        let vars = json!({ "kind": kind, "token_hash": token_hash });
        let taken: Option<LinkOwner> = self.store.find_row(TAKE_EMAIL_LINK, vars).await?;
        Ok(taken.map(|owner| owner.person_id))
    }
}
