mod brand_world;

use brand_world::BrandWorld;
use chrono::{Duration, Utc};
use kilat_core::domain::yes_guest::{
    GuestDraft, GuestEnd, GuestRepository, LinkReader, YesGuest, YesLinkDraft,
};
use uuid::Uuid;

const ALEX: &str = "alex@example.com";
const SAM: &str = "sam@example.com";
const MAX: i64 = 2;

impl BrandWorld {
    async fn add_guest(&self, workspace_id: Uuid, email: &str) -> GuestEnd {
        let draft = GuestDraft {
            id: Uuid::new_v4(),
            workspace_id,
            sender_id: self.person_id,
            email: email.to_string(),
        };
        let end = self.accounts.save_guest(&draft, MAX).await;
        end.expect("The guest was not saved.")
    }

    async fn load_guests(&self, workspace_id: Uuid) -> Vec<YesGuest> {
        let guests = self.accounts.list_guests(workspace_id).await;
        guests.expect("The guests were not read.")
    }

    async fn add_link(&self, workspace_id: Uuid, (reader, days): (LinkReader, i64)) -> String {
        let is_guest = matches!(reader, LinkReader::Guest(_));
        let token = Uuid::new_v4().to_string();
        let draft = YesLinkDraft {
            token_hash: token.clone(),
            workspace_id,
            reader,
            email: if is_guest { ALEX } else { SAM }.to_string(),
            expires_at: Utc::now() + Duration::days(days),
        };
        let saved = self.accounts.save_yes_link(&draft).await;
        saved.expect("The link was not saved.");
        token
    }

    async fn is_open(&self, token: &str) -> bool {
        let link = self.accounts.find_yes_link(token).await;
        link.expect("The link was not read.").is_some()
    }
}

#[tokio::test]
async fn save_guest_one_time() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let id = world.open_session("one").await.tenant.id;
    assert_eq!(world.add_guest(id, SAM).await, GuestEnd::Known);
    assert_eq!(world.add_guest(id, ALEX).await, GuestEnd::Saved);
    assert_eq!(world.add_guest(id, ALEX).await, GuestEnd::Known);
    let other = "kim@example.com";
    assert_eq!(world.add_guest(id, other).await, GuestEnd::Saved);
    let third = "lee@example.com";
    assert_eq!(world.add_guest(id, third).await, GuestEnd::Full);
    assert_eq!(world.load_guests(id).await.len(), 2);
    assert!(world.load_guests(Uuid::new_v4()).await.is_empty());
}

#[tokio::test]
async fn stop_link_of_guest() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let id = world.open_session("one").await.tenant.id;
    world.add_guest(id, ALEX).await;
    let guest = world.load_guests(id).await.remove(0);
    let link = world.add_link(id, (LinkReader::Guest(guest.id), 60)).await;
    let old = world.add_link(id, (LinkReader::Guest(guest.id), 0)).await;
    assert!(world.is_open(&link).await);
    assert!(!world.is_open(&old).await);
    let stopped = world.accounts.save_guest_stop(guest.id, true).await;
    stopped.expect("The stop was not saved.");
    assert!(world.load_guests(id).await[0].is_stopped);
    let other = world.accounts.delete_guest(Uuid::new_v4(), guest.id).await;
    other.expect("The guest was not read.");
    assert!(world.is_open(&link).await);
    let gone = world.accounts.delete_guest(id, guest.id).await;
    gone.expect("The guest was not removed.");
    assert!(!world.is_open(&link).await);
}

#[tokio::test]
async fn stop_link_of_owner() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let id = world.open_session("one").await.tenant.id;
    let link = world
        .add_link(id, (LinkReader::Owner(world.person_id), 60))
        .await;
    let other = (LinkReader::Owner(Uuid::new_v4()), 60);
    let other = world.add_link(id, other).await;
    assert!(world.is_open(&link).await);
    assert!(!world.is_open(&other).await);
    let query = "UPDATE people SET email = 'new@example.com' RETURN NONE";
    let changed = world.store.run(query, serde_json::json!({})).await;
    changed.expect("The email was not changed.");
    assert!(!world.is_open(&link).await);
}
