use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::{AccountDraft, Person};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::mail_choice::{DailyTurn, MailChoiceRepository, MailKind};
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

async fn create_person(accounts: &SurrealAccountRepository, email: &str) -> Person {
    let draft = AccountDraft {
        email: email.to_string(),
        password_hash: "hash".to_string(),
    };
    let person = accounts.create_account(&draft).await;
    person.expect("The account did not save.")
}

async fn list_readers(accounts: &SurrealAccountRepository, since: DateTime<Utc>) -> Vec<Uuid> {
    let readers = accounts.list_daily_readers(since).await;
    let readers = readers.expect("The readers did not load.");
    assert!(readers.iter().all(|reader| reader.workspace_ids.len() == 1));
    readers.iter().map(|reader| reader.person.id).collect()
}

#[tokio::test]
async fn save_mail_choices() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = create_person(&accounts, "sam@example.com").await;
    let saved = accounts.save_mail_key(person.id, "first").await;
    assert_eq!(saved.expect("The key did not save."), "first");
    let saved = accounts.save_mail_key(person.id, "second").await;
    assert_eq!(saved.expect("The key did not save."), "first");
    for is_on in [false, false, true, false] {
        let choice = (MailKind::Daily, is_on);
        let saved = accounts.save_mail_choice(person.id, choice).await;
        saved.expect("The choice did not save.");
    }
    let found = accounts.find_key_person("first").await;
    let found = found.expect("The search failed.").expect("Nobody is here.");
    assert_eq!(found.id, person.id);
    assert_eq!(found.mails.stopped, [MailKind::Daily]);
    let other = accounts.find_key_person("second").await;
    assert!(other.expect("The search failed.").is_none());
}

#[tokio::test]
async fn take_one_turn_daily() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = create_person(&accounts, "sam@example.com").await;
    let silent = create_person(&accounts, "ana@example.com").await;
    let now = Utc::now();
    let since = now - Duration::hours(20);
    assert!(list_readers(&accounts, since).await.is_empty());
    for id in [person.id, silent.id] {
        let saved = accounts.save_confirmation(id).await;
        saved.expect("The confirmation did not save.");
    }
    let stopped = accounts.save_mail_choice(silent.id, (MailKind::Daily, false));
    stopped.await.expect("The choice did not save.");
    assert_eq!(list_readers(&accounts, since).await, [person.id]);
    let turn = DailyTurn { now, since };
    let (first, second) = tokio::join!(
        accounts.take_daily_turn(person.id, turn),
        accounts.take_daily_turn(person.id, turn),
    );
    let count = [first, second].into_iter().flatten().filter(|taken| *taken);
    assert_eq!(count.count(), 1);
    assert!(list_readers(&accounts, since).await.is_empty());
    let posts = ["plan:1".to_string()];
    let saved = accounts.save_daily_posts(person.id, &posts).await;
    saved.expect("The posts did not save.");
    let found = accounts.find_mail_person(person.id).await;
    let found = found.expect("The search failed.").expect("Nobody is here.");
    assert_eq!(found.mails.daily_posts, posts);
}

#[tokio::test]
async fn save_mail_of_posts() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = create_person(&accounts, "sam@example.com").await;
    assert_eq!(person.mails.mailed_at, None);
    let (now, posts) = (Utc::now(), ["plan:1".to_string()]);
    let saved = accounts.save_post_mail(person.id, now).await;
    saved.expect("The time did not save.");
    let saved = accounts.save_late_posts(person.id, &posts).await;
    saved.expect("The late posts did not save.");
    let found = accounts.find_mail_person(person.id).await;
    let found = found.expect("The search failed.").expect("Nobody is here.");
    assert_eq!(found.mails.mailed_at, Some(now));
    assert_eq!(found.mails.late_posts, posts);
}

#[tokio::test]
async fn list_owners_of_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let first = create_person(&accounts, "first@example.com").await;
    let second = create_person(&accounts, "second@example.com").await;
    for id in [first.id, second.id] {
        let saved = accounts.save_confirmation(id).await;
        saved.expect("The confirmation did not save.");
    }
    let readers = accounts.list_daily_readers(Utc::now()).await;
    let readers = readers.expect("The table did not answer.");
    let own = readers.iter().find(|reader| reader.person.id == first.id);
    let own = own.expect("The first person has no workspace.");
    let people = accounts.list_bill_readers(own.workspace_ids[0]).await;
    let people = people.expect("The table did not answer.");
    let emails: Vec<&str> = people.iter().map(|person| person.email.as_str()).collect();
    assert_eq!(emails, ["first@example.com"]);
}
