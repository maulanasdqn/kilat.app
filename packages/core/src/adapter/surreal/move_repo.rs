use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::move_posts::save_moved_posts;
use super::retry::run_with_retries;
use super::tenant_repo::build_api_key;
use super::SurrealStore;
use crate::application::account_move::MovedWorkspace;
use crate::domain::error::DomainError;
use crate::domain::media::MEDIA_PATH;
use crate::domain::move_sheet::{MoveSheet, MoveSheetRepository};
use crate::domain::old_account::{MoveNumbers, MoveResult};
use crate::domain::port::Result;
use crate::domain::post::Post;

const CHECK_WORKSPACE: &str = "
    LET $key = <string>$moved.id;
    LET $sheet = type::record('moves', $key);
    LET $tenant = type::record('tenants', <uuid>$moved.id);
    LET $visits = (SELECT VALUE id FROM sessions WHERE tenant_id = $key LIMIT 1);
    IF $sheet.seen_at != NONE OR type::record('brands', $key).opened_at != NONE
        OR array::len($visits) > 0 { RETURN 'opened'; };
    LET $ids = $moved.people.map(|$one: any| $one.id);
    LET $emails = $moved.people.map(|$one: any| $one.email);
    LET $used = (SELECT VALUE id FROM people WHERE email IN $emails
        AND <string>record::id(id) NOT IN $ids);
    LET $taken = (SELECT VALUE id FROM tenants WHERE email = $moved.email AND id != $tenant);
    IF array::len($used) + array::len($taken) > 0 { RETURN 'email_in_use'; };";

const SAVE_WORKSPACE: &str = "
    UPSERT $tenant SET email = $moved.email, api_key = api_key ?? $api_key, plan = 'free',
        active = true, rate_limit_rpm = 10, concurrent_limit = 2, webhook_url = NULL,
        created_at = <datetime>$moved.created_at;
    FOR $one IN $moved.people {
        UPSERT type::record('people', <uuid>$one.id) SET email = $one.email,
            password_hash = $one.password_hash, is_unopened = true, created_at = <datetime>$one.created_at,
            confirmed_at = IF $one.confirmed_at { <datetime>$one.confirmed_at };
        UPSERT type::record('memberships', <uuid>$one.membership_id) SET person_id = $one.id,
            tenant_id = $key, role = $one.role, created_at = <datetime>$one.created_at;
        IF $one.has_second_step {
            UPSERT type::record('second_steps', <uuid>$one.id) SET is_lost = is_lost ?? true;
        };
    };
    IF $moved.brand {
        UPSERT type::record('brands', $key) MERGE object::extend($moved.brand, {
            countries: $moved.countries, writing: $moved.writing, time_zone: $moved.time_zone,
            created_at: <datetime>$moved.created_at, updated_at: time::now()
        });
        DELETE brand_follows WHERE workspace_id = $key;
        FOR $one IN $moved.follows {
            UPSERT type::record('brand_follows', [$key, $one.key]) SET workspace_id = $key,
                name = $one.name, created_at = time::now();
        };
    };
    IF $moved.period {
        UPSERT type::record('credit_periods', $key) SET period_id = $moved.period.id,
            plan = $moved.period.plan, granted = $moved.period.granted,
            used_before = $moved.period.used_before, starts_at = <datetime>$moved.period.starts_at,
            ends_at = <datetime>$moved.period.ends_at,
            open_until = <datetime>($moved.period.open_until ?? $moved.period.ends_at);
    };
    IF $moved.subscription {
        LET $paid = $moved.subscription;
        UPSERT type::record('subscriptions', $key) CONTENT object::extend($paid, {
            created_at: <datetime>$paid.created_at, starts_at: <datetime>$paid.starts_at,
            ends_at: <datetime>$paid.ends_at, workspace_id: $key, read_at: time::now()
        });
        UPSERT type::record('billing_customers', $key) SET customer_id = $paid.customer_id;
    };
    UPSERT $sheet SET before = $moved.numbers, waiting = $moved.waiting, moved_at = time::now();
    RETURN 'moved';";

const COUNT_NUMBERS: &str = "RETURN {
    LET $key = <string>$id;
    LET $people = (SELECT VALUE person_id FROM memberships WHERE tenant_id = $key);
    LET $period = (SELECT * FROM ONLY type::record('credit_periods', $key));
    LET $used = math::sum((SELECT VALUE amount FROM credit_uses
        WHERE period_id = $period.period_id AND state != 'returned'));
    LET $posts = (SELECT moved, plan FROM posts WHERE workspace_id = $key AND moved AND !is_deleted);
    LET $drafts = $posts.filter(|$one: any| !$one.moved.copy_of);
    LET $logo = type::record('brands', $key).logo_url ?? '';
    LET $logos = IF string::starts_with($logo, $media_path) { 1 } ELSE { 0 };
    RETURN {
        people: array::len($people.filter(|$one: any|
            record::exists(type::record('people', <uuid>$one)))),
        brands: IF record::exists(type::record('brands', $key)) { 1 } ELSE { 0 },
        credits: IF $period { $period.granted - $used } ELSE { 0 },
        plans: IF record::exists(type::record('subscriptions', $key)) { 1 } ELSE { 0 },
        drafts: array::len($drafts),
        files: math::sum($drafts.map(|$one: any| array::len($one.moved.files))) + $logos,
        planned_posts: array::len($posts.filter(|$one: any| array::len($one.plan.places ?? []) > 0)),
        planned_places: math::sum($posts.map(|$one: any| array::len($one.plan.places ?? [])))
    };
}";

pub struct SurrealMoveRepository {
    pub(super) store: SurrealStore,
}

impl SurrealMoveRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn run_move(&self, moved: &MovedWorkspace, query: &str) -> Result<MoveResult> {
        let vars = json!({ "moved": moved, "api_key": build_api_key() });
        let query = format!("RETURN {{ {CHECK_WORKSPACE} {query} }}");
        let result = self.store.find_row(&query, vars).await?;
        result.ok_or_else(|| DomainError::NotFound(format!("move of {}", moved.id)))
    }

    pub async fn find_result(&self, moved: &MovedWorkspace) -> Result<MoveResult> {
        self.run_move(moved, "RETURN 'moved';").await
    }

    pub async fn save_workspace(&self, moved: &MovedWorkspace) -> Result<MoveResult> {
        self.run_move(moved, SAVE_WORKSPACE).await
    }

    pub async fn save_posts(&self, workspace_id: Uuid, posts: &[Post]) -> Result<()> {
        save_moved_posts(&self.store, workspace_id, posts).await
    }

    pub async fn count_numbers(&self, workspace_id: Uuid) -> Result<MoveNumbers> {
        let vars = json!({ "id": workspace_id, "media_path": MEDIA_PATH });
        let numbers = self.store.find_row(COUNT_NUMBERS, vars).await?;
        Ok(numbers.unwrap_or_default())
    }

    pub async fn save_numbers(&self, workspace_id: Uuid, after: MoveNumbers) -> Result<()> {
        let query = "UPDATE type::record('moves', <string>$id) SET after = $after RETURN NONE";
        let vars = json!({ "id": workspace_id, "after": after });
        self.store.run(query, vars).await
    }
}

#[async_trait]
impl MoveSheetRepository for SurrealMoveRepository {
    async fn find_sheet(&self, workspace_id: Uuid) -> Result<Option<MoveSheet>> {
        let query = "SELECT before, after, waiting ?? {} AS waiting, seen_by ?? [] AS seen_by \
            FROM type::record('moves', <string>$id)";
        let vars = json!({ "id": workspace_id });
        self.store.find_row(query, vars).await
    }

    async fn save_seen(&self, workspace_id: Uuid, person_id: Uuid) -> Result<()> {
        let query = "UPDATE type::record('moves', <string>$id) SET \
            seen_at = seen_at ?? time::now(), \
            seen_by = array::union(seen_by ?? [], [$person]) RETURN NONE";
        let vars = json!({ "id": workspace_id, "person": person_id });
        run_with_retries(|| self.store.run(query, vars.clone())).await
    }
}
