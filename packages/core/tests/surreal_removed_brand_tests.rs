mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::mail_choice::MailChoiceRepository;
use kilat_core::domain::own_brand::{BrandOwner, OwnBrandRepository};
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_delivery::{Delivery, DeliveryRepository};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{PlanTurn, PostPlan};
use kilat_core::domain::post_port::PostDraft;
use kilat_core::domain::post_port::PostRepository;
use kilat_core::domain::removed_brand::{RemovedBrandRepository, RestoreResult, RestoreRules};
use uuid::Uuid;

impl BrandWorld {
    async fn build_pair() -> Option<(Self, [Uuid; 2])> {
        let world = Self::build().await?;
        let first = world.open_session("one").await.tenant.id;
        let second = world.add_brand(first, 2).await;
        Some((world, [first, second.expect("The brand was not created.")]))
    }

    fn get_owner(&self, workspace_id: Uuid) -> BrandOwner {
        BrandOwner {
            person_id: self.person_id,
            workspace_id,
        }
    }

    async fn remove_brand(&self, id: Uuid, now: DateTime<Utc>) -> bool {
        let removed = self.accounts.remove_own_brand(self.get_owner(id), now);
        removed.await.expect("The brand was not removed.")
    }

    async fn restore_brand(&self, id: Uuid, (max, now): (i64, DateTime<Utc>)) -> RestoreResult {
        let rules = RestoreRules { max, now };
        let result = self.accounts.restore_own_brand(self.get_owner(id), rules);
        result.await.expect("The query did not run.")
    }

    async fn list_brands(&self) -> Vec<Uuid> {
        let own = self.accounts.list_own_brands(self.person_id).await;
        own.expect("The brands were not read.")
    }

    async fn list_account(&self, id: Uuid) -> Vec<Uuid> {
        let own = self.accounts.list_account_brands(id).await;
        own.expect("The account was not read.")
    }

    async fn find_open(&self, token: &str) -> Option<Uuid> {
        self.load_session(token).await.map(|found| found.tenant.id)
    }
}

struct PlanWorld {
    posts: SurrealPostRepository,
    workspace_id: Uuid,
}

impl PlanWorld {
    async fn create_planned(&self, places: [PostPlace; 1], goes_out_at: DateTime<Utc>) -> Post {
        let draft = PostDraft::default();
        let created = self.posts.create_post(self.workspace_id, &draft).await;
        let auto_places = places.iter().copied();
        let auto_places = auto_places.filter(|place| *place == PostPlace::Wordpress);
        let post = Post {
            state: PostState::Ready,
            plan: Some(PostPlan {
                auto_places: auto_places.collect(),
                places: places.to_vec(),
                goes_out_at,
                time_zone: "UTC".to_string(),
                ..PostPlan::default()
            }),
            ..created.expect("The post was not created.")
        };
        let saved = self.posts.save_post(&post).await;
        saved.expect("The post was not saved.");
        post
    }

    async fn list_sent(&self, now: DateTime<Utc>) -> Vec<Uuid> {
        let rows = self.posts.list_sendable(now).await;
        let rows = rows.expect("The posts were not read.");
        rows.into_iter().map(|row| row.post.id).collect()
    }

    async fn count_reminders(&self, now: DateTime<Utc>) -> usize {
        let span = (now - Duration::hours(1), now);
        let rows = self.posts.take_due(PlanTurn::Remind, span).await;
        rows.expect("The posts were not read.").len()
    }

    async fn has_plan(&self, id: Uuid) -> bool {
        let found = self.posts.find_post(self.workspace_id, id).await;
        let found = found.expect("The post was not read.");
        found.expect("The post is missing.").plan.is_some()
    }
}

#[tokio::test]
async fn open_other_brand_after() {
    let Some((world, [first, second])) = BrandWorld::build_pair().await else {
        return;
    };
    let now = Utc::now();
    let opened = world.accounts.open_own_brand("one", second).await;
    assert!(opened.expect("The brand did not open."));
    let stranger = BrandOwner {
        person_id: Uuid::new_v4(),
        workspace_id: second,
    };
    let refused = world.accounts.remove_own_brand(stranger, now).await;
    assert!(!refused.expect("The query did not run."));
    assert!(world.remove_brand(second, now).await);
    assert_eq!(world.find_open("one").await, Some(first));
    assert_eq!(world.open_session("two").await.tenant.id, first);
    assert_eq!(world.list_brands().await, [first]);
    assert_eq!(world.list_account(first).await, [first]);
    let opened = world.accounts.open_own_brand("one", second).await;
    assert!(!opened.expect("The query did not run."));
    assert!(!world.remove_brand(first, now).await);
    assert!(!world.remove_brand(second, now).await);
}

#[tokio::test]
async fn remove_first_brand() {
    let Some((world, [first, second])) = BrandWorld::build_pair().await else {
        return;
    };
    let now = Utc::now();
    world
        .run(
            "UPDATE people SET confirmed_at = time::now() WHERE $id",
            first,
        )
        .await;
    assert!(world.remove_brand(first, now).await);
    assert_eq!(world.find_open("one").await, Some(second));
    assert_eq!(world.list_account(second).await, [second]);
    let owners = world.accounts.list_owners(first).await;
    assert_eq!(owners.expect("The owners were not read.").len(), 1);
    let readers = world.accounts.list_daily_readers(now).await;
    let readers = readers.expect("The readers were not read.");
    assert_eq!(readers[0].workspace_ids, [second]);
    let third = world.add_brand(second, 2).await;
    let third = third.expect("The free place was not used.");
    assert_eq!(world.add_brand(second, 2).await, None);
    assert_eq!(
        world.restore_brand(first, (2, now)).await,
        RestoreResult::Full
    );
    let back = world.restore_brand(first, (3, now)).await;
    assert_eq!(back, RestoreResult::Restored);
    assert_eq!(world.list_brands().await, [first, second, third]);
    let again = world.restore_brand(first, (9, now)).await;
    assert_eq!(again, RestoreResult::Missing);
}

#[tokio::test]
async fn hide_brand_after_month() {
    let Some((world, [_, second])) = BrandWorld::build_pair().await else {
        return;
    };
    let now = Utc::now();
    assert!(world.remove_brand(second, now).await);
    let list = |now| world.accounts.list_removed_brands(world.person_id, now);
    let removed = list(now).await.expect("The brands were not read.");
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].id, second);
    let late = now + Duration::days(32);
    assert_eq!(list(late).await.expect("The brands were not read."), []);
    let result = world.restore_brand(second, (9, late)).await;
    assert_eq!(result, RestoreResult::Missing);
}

#[tokio::test]
async fn stop_posts_of_removed() {
    let Some((world, [_, workspace_id])) = BrandWorld::build_pair().await else {
        return;
    };
    let plans = PlanWorld {
        posts: SurrealPostRepository::new(world.store.clone()),
        workspace_id,
    };
    let (now, minute) = (Utc::now(), Duration::minutes(1));
    let later = now + minute * 5;
    let waiting = plans.create_planned([PostPlace::Instagram], now - minute);
    let waiting = waiting.await;
    let auto = plans.create_planned([PostPlace::Wordpress], now + minute);
    let auto = auto.await;
    let phone = plans.create_planned([PostPlace::Instagram], now + minute);
    let phone = phone.await;
    let next = plans.create_planned([PostPlace::Wordpress], now + minute * 60);
    let next = next.await;
    assert_eq!(plans.list_sent(later).await, [auto.id]);
    assert!(world.remove_brand(workspace_id, now).await);
    assert_eq!(plans.list_sent(later).await, [] as [Uuid; 0]);
    assert_eq!(plans.count_reminders(later).await, 0);
    let taken = Delivery::default().build_taken(later);
    let taken = plans.posts.try_take_post(&auto, &taken).await;
    assert!(!taken.expect("The query did not run."));
    let back = world.restore_brand(workspace_id, (2, later)).await;
    assert_eq!(back, RestoreResult::Restored);
    assert_eq!(plans.list_sent(later).await, [] as [Uuid; 0]);
    let mut kept = Vec::new();
    for post in [&waiting, &auto, &phone, &next] {
        kept.push(plans.has_plan(post.id).await);
    }
    assert_eq!(kept, [true, false, false, true]);
    assert_eq!(plans.list_sent(now + minute * 61).await, [next.id]);
}
