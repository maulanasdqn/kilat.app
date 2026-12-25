#![cfg(feature = "memory")]

mod account_world;

use account_world::{build_credentials, build_world, World, EMAIL, PASSWORD};
use kilat_core::application::account_service::OpenSession;
use kilat_core::domain::account::Credentials;

const NEW_EMAIL: &str = "sam@new.example";

fn build_wish(email: &str, password: &str) -> Credentials {
    Credentials {
        email: email.to_string(),
        password: password.to_string(),
    }
}

fn read_last_token(world: &World) -> String {
    let mails = world.mailer.list_mails();
    let text = &mails.last().expect("No mail left.").text;
    let (_, rest) = text
        .split_once("/new-email?token=")
        .expect("The mail has no link.");
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    rest[..end].to_string()
}

async fn open_account(world: &World) -> OpenSession {
    let login = build_credentials(PASSWORD);
    let opened = world.service.create_account(&login).await;
    opened.expect("The account did not save.")
}

async fn send_link(world: &World, opened: &OpenSession) -> String {
    let wish = build_wish(" Sam@New.example ", PASSWORD);
    let sent = world.service.send_email_change(&opened.person, &wish);
    sent.await.expect("The link did not go out.");
    read_last_token(world)
}

#[tokio::test]
async fn move_login_after_link() {
    let world = build_world();
    let opened = open_account(&world).await;
    let token = send_link(&world, &opened).await;
    let login = build_wish(NEW_EMAIL, PASSWORD);
    assert!(world.service.open_session(&login).await.is_err());
    let answer = world
        .service
        .accept_new_email((opened.person.id, &token), Some("help@example.com"))
        .await;
    let saved = answer.expect("The new email did not save.");
    assert_eq!((&*saved.old_email, &*saved.email), (EMAIL, NEW_EMAIL));
    let mails = world.mailer.list_mails();
    let last = mails.last().expect("The old email got no mail.");
    assert_eq!(last.to, EMAIL);
    assert!(last.text.contains("help@example.com"));
    assert!(!last.text.contains(NEW_EMAIL));
    assert!(world.service.open_session(&login).await.is_ok());
    let old_login = build_credentials(PASSWORD);
    assert!(world.service.open_session(&old_login).await.is_err());
    let again = world
        .service
        .accept_new_email((opened.person.id, &token), None);
    assert!(again.await.is_err());
}

#[tokio::test]
async fn reject_wrong_wishes() {
    let world = build_world();
    let opened = open_account(&world).await;
    let count = world.mailer.list_mails().len();
    for wish in [
        build_wish(NEW_EMAIL, "wrong words 1"),
        build_wish(EMAIL, PASSWORD),
        build_wish("no email", PASSWORD),
    ] {
        let sent = world.service.send_email_change(&opened.person, &wish);
        assert!(sent.await.is_err());
    }
    assert_eq!(world.mailer.list_mails().len(), count);
}

#[tokio::test]
async fn send_note_to_owner() {
    let world = build_world();
    let opened = open_account(&world).await;
    let other = build_wish("ada@example.com", PASSWORD);
    let created = world.service.create_account(&other).await;
    created.expect("The other account did not save.");
    let sent = world.service.send_email_change(&opened.person, &other);
    sent.await.expect("The answer must stay the same.");
    let mails = world.mailer.list_mails();
    let last = mails.last().expect("The owner got no mail.");
    assert_eq!(last.to, "ada@example.com");
    assert!(!last.text.contains("token="));
    assert!(!last.text.contains(EMAIL));
}

#[tokio::test]
async fn stop_link_of_wish() {
    let world = build_world();
    let opened = open_account(&world).await;
    let person_id = opened.person.id;
    let first = send_link(&world, &opened).await;
    let second = send_link(&world, &opened).await;
    let stranger = (uuid::Uuid::new_v4(), &*second);
    for wrong in [(person_id, &*first), stranger] {
        assert!(world.service.accept_new_email(wrong, None).await.is_err());
    }
    let sent = world.service.send_reset(EMAIL).await;
    sent.expect("The reset failed.");
    let mails = world.mailer.list_mails();
    let text = &mails.last().expect("No mail left.").text;
    let (_, rest) = text.split_once("?token=").expect("The mail has no link.");
    let token = rest.split_whitespace().next().unwrap_or_default();
    let saved = world.service.save_new_password(token, "tea leaves 2027");
    saved.await.expect("The password did not save.");
    let late = world.service.accept_new_email((person_id, &second), None);
    assert!(late.await.is_err());
}
