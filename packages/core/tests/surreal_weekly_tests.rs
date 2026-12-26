use chrono::NaiveDate;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post_plan::PostPlace;
use kilat_core::domain::weekly_posts::{FewReason, WeeklyEnd, WeeklyPosts, WeeklyRepository};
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

fn build_day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).unwrap()
}

#[tokio::test]
async fn take_each_monday_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let id = Uuid::new_v4();
    assert!(posts.find_weekly(id).await.unwrap().is_none());
    assert!(!posts.take_monday(id, build_day(4)).await.unwrap());
    let weekly = WeeklyPosts {
        workspace_id: id,
        person_id: Uuid::new_v4(),
        is_on: true,
        count: 3,
        places: vec![PostPlace::Instagram, PostPlace::X],
        next_monday: build_day(4),
        last: None,
    };
    posts.save_weekly(&weekly).await.unwrap();
    assert_eq!(
        posts.list_weekly().await.unwrap(),
        std::slice::from_ref(&weekly)
    );
    let monday = build_day(4);
    let (one, two) = tokio::join!(posts.take_monday(id, monday), posts.take_monday(id, monday));
    assert_ne!(one.unwrap(), two.unwrap());
    posts.restore_monday(id, monday).await.unwrap();
    assert!(posts.take_monday(id, monday).await.unwrap());
    let end = WeeklyEnd {
        monday,
        wanted: 3,
        made: 2,
        reason: Some(FewReason::Credits),
    };
    posts.save_weekly_end(id, end).await.unwrap();
    let found = posts.find_weekly(id).await.unwrap().unwrap();
    assert_eq!((found.last, found.next_monday), (Some(end), build_day(11)));
    posts.stop_weekly(id).await.unwrap();
    assert!(posts.list_weekly().await.unwrap().is_empty());
    assert!(!posts.take_monday(id, build_day(11)).await.unwrap());
}
