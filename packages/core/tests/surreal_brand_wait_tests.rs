mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::brand_wait::{BrandWait, BrandWaitRepository};
use kilat_core::domain::mail_choice::MailChoiceRepository;
use kilat_core::domain::own_brand::OwnBrandRepository;
use kilat_core::domain::post::{Post, PostState, PostWords};
use kilat_core::domain::post_delivery::DeliveryRepository;
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{PlanTurn, PostPlan};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use uuid::Uuid;

struct WaitWorld {
    brands: BrandWorld,
    posts: SurrealPostRepository,
    first: Uuid,
    second: Uuid,
}

impl WaitWorld {
    async fn build() -> Option<Self> {
        let brands = BrandWorld::build().await?;
        let first = brands.open_session("one").await.tenant.id;
        let second = brands.add_brand(first, 2).await;
        Some(Self {
            posts: SurrealPostRepository::new(brands.store.clone()),
            brands,
            first,
            second: second.expect("The brand was not created."),
        })
    }

    async fn create_planned(&self, goes_out_at: DateTime<Utc>) -> Uuid {
        let draft = PostDraft::default();
        let created = self.posts.create_post(self.second, &draft).await;
        let post = Post {
            state: PostState::Ready,
            words: PostWords {
                first_line: "Fresh beans.".to_string(),
                text: "Roasted on Monday.".to_string(),
                last_line: String::new(),
            },
            plan: Some(PostPlan {
                auto_places: vec![PostPlace::Wordpress],
                places: vec![PostPlace::Wordpress],
                goes_out_at,
                time_zone: "UTC".to_string(),
                ..PostPlan::default()
            }),
            ..created.expect("The post was not created.")
        };
        let saved = self.posts.save_post(&post).await;
        saved.expect("The post was not saved.");
        post.id
    }

    async fn save_wait(&self, waits_from: Option<DateTime<Utc>>, now: DateTime<Utc>) {
        let id = self.second;
        let waits = [BrandWait { id, waits_from }];
        let saved = self.brands.accounts.save_brand_waits(&waits, now).await;
        saved.expect("The wait was not saved.");
    }

    async fn list_sent(&self, now: DateTime<Utc>) -> Vec<Uuid> {
        let rows = self.posts.list_sendable(now).await;
        let rows = rows.expect("The posts were not read.");
        rows.into_iter().map(|row| row.post.id).collect()
    }

    async fn list_mail_brands(&self, now: DateTime<Utc>) -> Vec<Uuid> {
        let query = "UPDATE people SET confirmed_at = time::now() WHERE $id";
        self.brands.run(query, self.first).await;
        let readers = self.brands.accounts.list_daily_readers(now).await;
        let readers = readers.expect("The readers were not read.");
        readers[0].workspace_ids.clone()
    }
}

#[tokio::test]
async fn count_posts_of_brands() {
    let Some(world) = WaitWorld::build().await else {
        return;
    };
    let now = Utc::now();
    world.create_planned(now).await;
    let from = now + Duration::days(3);
    world.save_wait(Some(from), now).await;
    let accounts = &world.brands.accounts;
    let turns = accounts.list_brand_turns(world.second, now - Duration::days(1));
    let turns = turns.await.expect("The brands were not read.");
    assert_eq!([turns[0].id, turns[1].id], [world.first, world.second]);
    assert_eq!([turns[0].posts, turns[1].posts], [0, 1]);
    assert_eq!(turns[0].waits_from, None);
    assert_eq!(
        turns[1].waits_from.map(|at| at.timestamp()),
        Some(from.timestamp())
    );
    let turns = accounts.list_brand_turns(world.first, now + Duration::days(1));
    assert_eq!(turns.await.expect("The brands were not read.")[1].posts, 0);
    let wait = accounts.find_brand_wait(world.first).await;
    assert_eq!(wait.expect("The wait was not read."), None);
    let wait = accounts.find_brand_wait(world.second).await;
    assert!(wait.expect("The wait was not read.").is_some());
}

#[tokio::test]
async fn save_plan_of_open() {
    let Some(world) = WaitWorld::build().await else {
        return;
    };
    let now = Utc::now();
    let due = world.create_planned(now - Duration::minutes(5)).await;
    world.save_wait(None, now).await;
    assert_eq!(world.list_sent(now).await, [due]);
}

#[tokio::test]
async fn stop_work_of_waiting() {
    let Some(world) = WaitWorld::build().await else {
        return;
    };
    let now = Utc::now();
    let due = world.create_planned(now - Duration::minutes(5)).await;
    let next = world.create_planned(now + Duration::days(1)).await;
    world.save_wait(Some(now + Duration::days(1)), now).await;
    assert_eq!(world.list_sent(now).await, [due]);
    assert_eq!(
        world.list_mail_brands(now).await,
        [world.first, world.second]
    );
    world
        .save_wait(Some(now - Duration::minutes(10)), now)
        .await;
    assert_eq!(world.list_sent(now).await, [] as [Uuid; 0]);
    assert_eq!(world.list_mail_brands(now).await, [world.first]);
    let span = (now - Duration::hours(1), now);
    let rows = world.posts.take_due(PlanTurn::Remind, span).await;
    assert_eq!(rows.expect("The posts were not read.").len(), 0);
    world.save_wait(None, now).await;
    assert_eq!(world.list_sent(now).await, [] as [Uuid; 0]);
    let later = now + Duration::days(2);
    assert_eq!(world.list_sent(later).await, [next]);
    assert_eq!(
        world.list_mail_brands(now).await,
        [world.first, world.second]
    );
}

#[tokio::test]
async fn find_time_of_brand() {
    let Some(world) = WaitWorld::build().await else {
        return;
    };
    let accounts = &world.brands.accounts;
    let person_id = world.brands.person_id;
    let empty = accounts.find_open_time(person_id).await;
    assert_eq!(empty.expect("The time was not read."), None);
    let opened = accounts.open_own_brand("one", world.second).await;
    assert!(opened.expect("The brand was not opened."));
    let time = accounts.find_open_time(person_id).await;
    assert!(time.expect("The time was not read.").is_some());
}
