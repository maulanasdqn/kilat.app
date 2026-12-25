mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::account::AccountDraft;
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::left_account::{LeftAccount, LeftAccountRepository};
use kilat_core::domain::mail_choice::MailChoiceRepository;
use kilat_core::domain::own_brand::OwnBrandRepository;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_delivery::DeliveryRepository;
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::PostPlan;
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use uuid::Uuid;

const JOIN: &str = "CREATE memberships SET person_id = $id, tenant_id = <string>rand::uuid::v4(), \
    role = 'editor', created_at = time::now()";

impl BrandWorld {
    async fn hide(&self, now: DateTime<Utc>) -> bool {
        let hidden = self.accounts.hide_account(self.person_id, now).await;
        hidden.expect("The account was not hidden.")
    }

    async fn restore(&self, now: DateTime<Utc>) -> bool {
        let done = self.accounts.restore_account(self.person_id, now).await;
        done.expect("The account did not come back.")
    }

    async fn find_left(&self, now: DateTime<Utc>) -> Option<LeftAccount> {
        let found = self.accounts.find_left("after", now).await;
        found.expect("The account was not read.")
    }

    async fn list_own(&self) -> Vec<Uuid> {
        let own = self.accounts.list_own_brands(self.person_id).await;
        own.expect("The brands were not read.")
    }

    async fn save_login(&self, token: &str) {
        let draft = kilat_core::domain::account::SessionDraft {
            person_id: self.person_id,
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::days(90),
        };
        let saved = self.accounts.save_session(&draft).await;
        saved.expect("The session was not saved.");
    }
}

async fn create_planned(
    posts: &SurrealPostRepository,
    (workspace_id, goes_out_at): (Uuid, DateTime<Utc>),
) -> Post {
    let created = posts.create_post(workspace_id, &PostDraft::default()).await;
    let post = Post {
        state: PostState::Ready,
        plan: Some(PostPlan {
            auto_places: vec![PostPlace::Wordpress],
            places: vec![PostPlace::Wordpress],
            goes_out_at,
            time_zone: "UTC".to_string(),
            ..PostPlan::default()
        }),
        ..created.expect("The post was not created.")
    };
    let saved = posts.save_post(&post).await;
    saved.expect("The post was not saved.");
    post
}

async fn list_sent(posts: &SurrealPostRepository, now: DateTime<Utc>) -> Vec<Uuid> {
    let rows = posts.list_sendable(now).await;
    let rows = rows.expect("The posts were not read.");
    rows.into_iter().map(|row| row.post.id).collect()
}

#[tokio::test]
async fn hide_and_restore() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("before").await.tenant.id;
    let second = world.add_brand(first, 2).await;
    let second = second.expect("The brand was not created.");
    world.run(JOIN, world.person_id).await;
    let now = Utc::now();
    let leaving = world.accounts.load_leaving(world.person_id).await;
    let leaving = leaving.expect("The account was not read.");
    assert_eq!(leaving.brand_ids, [first, second]);
    assert_eq!(
        (leaving.account_ids, leaving.other_people),
        (vec![first], 0)
    );
    assert!(world.hide(now).await);
    assert!(!world.hide(now).await);
    assert!(world.load_session("before").await.is_none());
    assert_eq!(world.list_own().await, [] as [Uuid; 0]);
    let owners = world.accounts.list_owners(first).await;
    assert!(owners.expect("The owners were not read.").is_empty());
    world.save_login("after").await;
    assert!(world.load_session("after").await.is_none());
    let left = world.find_left(now).await.expect("The account is missing.");
    assert_eq!(left.brand_ids, [first, second]);
    let late = now + Duration::days(31);
    assert_eq!(world.find_left(late).await, None);
    assert!(!world.restore(late).await);
    assert!(world.restore(now).await);
    assert!(!world.restore(now).await);
    let opened = world.load_session("after").await;
    assert_eq!(opened.expect("No session opened.").tenant.id, first);
    assert_eq!(world.list_own().await.len(), 3);
}

#[tokio::test]
async fn stop_posts_while_away() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let brand = world.open_session("before").await.tenant.id;
    let posts = SurrealPostRepository::new(world.store.clone());
    let (now, minute) = (Utc::now(), Duration::minutes(1));
    let soon = create_planned(&posts, (brand, now + minute)).await;
    let next = create_planned(&posts, (brand, now + minute * 60)).await;
    let later = now + minute * 5;
    assert_eq!(list_sent(&posts, later).await, [soon.id]);
    assert!(world.hide(now).await);
    assert_eq!(list_sent(&posts, now + minute * 90).await, [] as [Uuid; 0]);
    assert!(world.restore(later).await);
    assert_eq!(list_sent(&posts, later).await, [] as [Uuid; 0]);
    assert_eq!(list_sent(&posts, now + minute * 61).await, [next.id]);
}

#[tokio::test]
async fn use_email_after_month() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let draft = AccountDraft {
        email: "sam@example.com".to_string(),
        password_hash: "hash".to_string(),
    };
    assert!(world.hide(Utc::now() - Duration::days(29)).await);
    assert!(world.accounts.create_account(&draft).await.is_err());
    let old = "UPDATE people SET left_at = left_at - 2d WHERE $id";
    world.run(old, world.person_id).await;
    let created = world.accounts.create_account(&draft).await;
    let created = created.expect("The email is not free.");
    assert_ne!(created.id, world.person_id);
}

#[tokio::test]
async fn restore_brand_of_partner() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let brand = world.open_session("before").await.tenant.id;
    let join = format!("CREATE memberships SET person_id = 'kim', tenant_id = '{brand}', role = 'owner', created_at = time::now(), note = $id");
    world.run(&join, brand).await;
    let leaving = world.accounts.load_leaving(world.person_id).await;
    let leaving = leaving.expect("The account was not read.");
    assert_eq!((leaving.brand_ids, leaving.account_ids), (vec![], vec![]));
    assert!(world.hide(Utc::now()).await);
    world.save_login("after").await;
    assert!(world.restore(Utc::now()).await);
    assert_eq!(world.list_own().await, [brand]);
}
