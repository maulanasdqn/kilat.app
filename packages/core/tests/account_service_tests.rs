#![cfg(feature = "memory")]

mod account_world;

use account_world::{build_credentials, build_world, EMAIL, PASSWORD};
use kilat_core::domain::error::DomainError;

#[tokio::test]
async fn creates_an_account_with_a_session() {
    let world = build_world();
    let opened = world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    let signed_in = world
        .service
        .find_session(&opened.token)
        .await
        .expect("The search failed.")
        .expect("The session is missing.");
    assert_eq!(signed_in.person.email, EMAIL);
    assert!(!signed_in.person.is_confirmed());
    assert_eq!(world.mailer.list_mails()[0].to, EMAIL);
    let again = world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await;
    assert!(matches!(again, Err(DomainError::AlreadyExists(_))));
}

#[tokio::test]
async fn rejects_wrong_credentials_alike() {
    let world = build_world();
    let unknown = world
        .service
        .open_session(&build_credentials(PASSWORD))
        .await;
    assert!(matches!(unknown, Err(DomainError::WrongCredentials)));
    world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    let wrong = world
        .service
        .open_session(&build_credentials("coffee bean"))
        .await;
    assert!(matches!(wrong, Err(DomainError::WrongCredentials)));
    assert!(world
        .service
        .open_session(&build_credentials(PASSWORD))
        .await
        .is_ok());
}

#[tokio::test]
async fn deletes_the_session_at_logout() {
    let world = build_world();
    let opened = world
        .service
        .create_account(&build_credentials(PASSWORD))
        .await
        .expect("The account did not save.");
    world
        .service
        .delete_session(&opened.token)
        .await
        .expect("The logout failed.");
    let found = world
        .service
        .find_session(&opened.token)
        .await
        .expect("The search failed.");
    assert!(found.is_none());
}
