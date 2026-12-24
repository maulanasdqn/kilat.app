#![cfg(feature = "memory")]

mod account_world;

use account_world::{build_credentials, build_world, World, PASSWORD};

const NEW_PASSWORD: &str = "tea leaves 2027";

fn read_last_token(world: &World) -> String {
    let mails = world.mailer.list_mails();
    let text = &mails.last().expect("No mail left.").text;
    let start = text.find("?token=").expect("The mail has no link.") + "?token=".len();
    text[start..]
        .chars()
        .take_while(|letter| !letter.is_whitespace())
        .collect()
}

#[tokio::test]
async fn confirms_the_email_one_time() {
    let world = build_world();
    let opened = world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    let token = read_last_token(&world);
    assert!(world
        .service
        .save_new_password(&token, NEW_PASSWORD)
        .await
        .is_err());
    world
        .service
        .confirm_email(opened.person.id, &token)
        .await
        .expect("The link failed.");
    let found = world
        .service
        .find_session(&opened.token)
        .await
        .expect("The search failed.");
    assert!(found
        .expect("The session is missing.")
        .person
        .is_confirmed());
    assert!(world
        .service
        .confirm_email(opened.person.id, &token)
        .await
        .is_err());
}

#[tokio::test]
async fn saves_a_new_password() {
    let world = build_world();
    let opened = world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    world
        .service
        .send_reset(" SAM@example.com ")
        .await
        .expect("The reset failed.");
    let token = read_last_token(&world);
    assert!(world
        .service
        .save_new_password(&token, "short")
        .await
        .is_err());
    world
        .service
        .save_new_password(&token, NEW_PASSWORD)
        .await
        .expect("The new password did not save.");
    let found = world
        .service
        .find_session(&opened.token)
        .await
        .expect("The search failed.");
    assert!(found.is_none());
    assert!(world
        .service
        .open_session(&build_credentials(PASSWORD))
        .await
        .is_err());
    assert!(world
        .service
        .open_session(&build_credentials(NEW_PASSWORD))
        .await
        .is_ok());
    assert!(world
        .service
        .save_new_password(&token, NEW_PASSWORD)
        .await
        .is_err());
}

#[tokio::test]
async fn sends_no_reset_to_strangers() {
    let world = build_world();
    world
        .service
        .send_reset("nobody@example.com")
        .await
        .expect("The reset failed.");
    assert!(world.mailer.list_mails().is_empty());
}

#[tokio::test]
async fn rejects_a_link_of_another_person() {
    let world = build_world();
    world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    let token = read_last_token(&world);
    let stranger_id = uuid::Uuid::new_v4();
    assert!(world
        .service
        .confirm_email(stranger_id, &token)
        .await
        .is_err());
}
