mod brand_world;

use brand_world::BrandWorld;
use chrono::{Duration, Utc};
use kilat_core::domain::account::{AccountDraft, MemberRole, Person, SessionDraft};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::left_account::LeftAccountRepository;
use kilat_core::domain::own_brand::OwnBrandRepository;
use kilat_core::domain::team::{InviteDraft, InviteEnd, TeamRepository};
use uuid::Uuid;

const ROBIN: &str = "robin@example.com";
const MAX: i64 = 3;

impl BrandWorld {
    fn build_invite(&self, workspace_id: Uuid, (email, token): (&str, &str)) -> InviteDraft {
        InviteDraft {
            id: Uuid::new_v4(),
            workspace_id,
            sender_id: self.person_id,
            email: email.to_string(),
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::days(7),
        }
    }

    async fn send_invite(&self, id: Uuid, wanted: (&str, &str)) -> InviteEnd {
        let draft = self.build_invite(id, wanted);
        let end = self.accounts.save_invite(&draft, MAX).await;
        end.expect("The invite was not saved.")
    }

    async fn create_robin(&self, token: &str) -> Option<Person> {
        let draft = AccountDraft {
            email: String::new(),
            password_hash: "hash".to_string(),
        };
        let created = self.accounts.create_member(token, &draft).await;
        created.expect("The person was not created.")
    }

    async fn join(&self, token: &str, person_id: Uuid) -> Option<Uuid> {
        let joined = self.accounts.use_invite(token, person_id).await;
        joined.expect("The invite was not read.")
    }

    async fn find_used(&self, token: &str, person_id: Uuid) -> Option<Uuid> {
        let found = self.accounts.find_used_invite(token, person_id).await;
        found.expect("The used invite was not read.")
    }

    async fn list_emails(&self, id: Uuid) -> Vec<(String, MemberRole)> {
        let people = self.accounts.list_people(id).await;
        let people = people.expect("The people were not read.");
        let rows = people.into_iter().map(|person| (person.email, person.role));
        rows.collect()
    }

    async fn list_brands_of(&self, person_id: Uuid) -> Vec<Uuid> {
        let own = self.accounts.list_own_brands(person_id).await;
        own.expect("The brands were not read.")
    }

    async fn count_invites(&self, id: Uuid) -> usize {
        let invites = self.accounts.list_invites(id).await;
        invites.expect("The invites were not read.").len()
    }

    async fn log_in(&self, person_id: Uuid, token: &str) {
        let draft = SessionDraft {
            person_id,
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::days(1),
        };
        let saved = self.accounts.save_session(&draft).await;
        saved.expect("The session was not saved.");
    }
}

#[tokio::test]
async fn join_each_brand() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    let second = world.add_brand(first, 3).await.unwrap_or_default();
    assert_eq!(
        world.send_invite(second, (ROBIN, "t1")).await,
        InviteEnd::Saved
    );
    let found = world.accounts.find_invite("t1").await;
    let found = found.expect("The invite was not read.");
    let found = found.expect("The invite is not there.");
    assert_eq!(
        (found.workspace_id, &*found.sender_email),
        (first, "sam@example.com")
    );
    let robin = world.create_robin("t1").await.expect("No person joined.");
    assert_eq!(robin.email, ROBIN);
    assert!(robin.is_confirmed());
    assert!(world.create_robin("t1").await.is_none());
    assert_eq!(world.find_used("t1", robin.id).await, Some(first));
    assert_eq!(world.find_used("t1", world.person_id).await, None);
    assert_eq!(world.count_invites(first).await, 0);
    assert_eq!(world.list_brands_of(robin.id).await, [first, second]);
    let people = world.list_emails(second).await;
    let sam = ("sam@example.com".to_string(), MemberRole::Owner);
    assert_eq!(people, [sam, (ROBIN.to_string(), MemberRole::Editor)]);
    world.log_in(robin.id, "robin").await;
    let session = world.load_session("robin").await;
    let session = session.expect("No session opened.");
    assert_eq!(
        (session.tenant.id, session.role),
        (first, MemberRole::Editor)
    );
    let third = world.add_brand(first, 3).await.unwrap_or_default();
    assert_eq!(world.list_brands_of(robin.id).await, [first, second, third]);
}

#[tokio::test]
async fn hide_person_who_left() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    world.send_invite(first, (ROBIN, "t1")).await;
    let robin = world.create_robin("t1").await.expect("No person joined.");
    let hidden = world.accounts.hide_account(robin.id, Utc::now()).await;
    assert!(hidden.expect("The account was not hidden."));
    let second = world.add_brand(first, 3).await.unwrap_or_default();
    assert_eq!(world.list_emails(second).await.len(), 1);
    let done = world.accounts.restore_account(robin.id, Utc::now()).await;
    assert!(done.expect("The account did not come back."));
    assert_eq!(world.list_brands_of(robin.id).await, [first]);
}

#[tokio::test]
async fn count_open_invites() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    let sam = ("sam@example.com", "t0");
    assert_eq!(world.send_invite(first, sam).await, InviteEnd::Known);
    assert_eq!(
        world.send_invite(first, (ROBIN, "t1")).await,
        InviteEnd::Saved
    );
    assert_eq!(
        world.send_invite(first, (ROBIN, "t2")).await,
        InviteEnd::Saved
    );
    let kim = ("kim@example.com", "t3");
    assert_eq!(world.send_invite(first, kim).await, InviteEnd::Saved);
    let alex = ("alex@example.com", "t4");
    assert_eq!(world.send_invite(first, alex).await, InviteEnd::Full);
    assert_eq!(world.count_invites(first).await, 2);
    let old = world.accounts.find_invite("t1").await;
    assert_eq!(old.expect("The invite was not read."), None);
    world
        .run(
            "UPDATE team_invites SET expires_at = time::now() - 1m WHERE token_hash = 't3'",
            first,
        )
        .await;
    assert_eq!(world.send_invite(first, alex).await, InviteEnd::Saved);
    assert!(world.create_robin("t3").await.is_none());
}

#[tokio::test]
async fn move_removed_person_out() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    world.send_invite(first, (ROBIN, "t1")).await;
    let robin = world.create_robin("t1").await.expect("No person joined.");
    world.log_in(robin.id, "robin").await;
    let removed = world.accounts.remove_person(first, world.person_id).await;
    assert!(!removed.expect("The query did not run."));
    let removed = world.accounts.remove_person(first, robin.id).await;
    assert!(removed.expect("The query did not run."));
    let session = world.load_session("robin").await;
    let session = session.expect("The person has no own workspace.");
    assert_ne!(session.tenant.id, first);
    assert_eq!(session.role, MemberRole::Owner);
    assert_eq!(world.list_brands_of(robin.id).await, [session.tenant.id]);
    world.send_invite(first, (ROBIN, "t2")).await;
    assert_eq!(world.join("t2", world.person_id).await, None);
    assert_eq!(world.join("t2", robin.id).await, Some(first));
    assert_eq!(world.list_brands_of(robin.id).await.len(), 2);
    let removed = world.accounts.remove_person(first, robin.id).await;
    assert!(removed.expect("The query did not run."));
    assert_eq!(world.list_brands_of(robin.id).await, [session.tenant.id]);
}
