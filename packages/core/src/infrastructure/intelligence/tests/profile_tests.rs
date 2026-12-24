use crate::domain::entity::*;
use crate::domain::error::DomainError;

use super::test_helpers::*;

#[tokio::test]
async fn select_named_profile() {
    let rotator = build_rotator(vec!["win11", "macos14"]);
    let request = build_request(
        ProxyStrategy::None,
        ProfileStrategy::Named {
            name: "win11".into(),
        },
        None,
    );
    let result = rotator.select(&request).await.unwrap();
    assert_eq!(result, "win11");
}

#[tokio::test]
async fn select_auto_round_robin() {
    let rotator = build_rotator(vec!["win11", "macos14", "linux"]);
    let request = build_request(ProxyStrategy::None, ProfileStrategy::Auto, None);

    let first = rotator.select(&request).await.unwrap();
    let second = rotator.select(&request).await.unwrap();
    let third = rotator.select(&request).await.unwrap();
    let fourth = rotator.select(&request).await.unwrap();

    assert_ne!(first, second);
    assert_ne!(second, third);
    assert_eq!(first, fourth);
}

#[tokio::test]
async fn select_random_profile() {
    let profiles = vec!["win11", "macos14", "linux"];
    let rotator = build_rotator(profiles.clone());
    let request = build_request(ProxyStrategy::None, ProfileStrategy::Random, None);
    let result = rotator.select(&request).await.unwrap();
    assert!(profiles.contains(&result.as_str()));
}

#[tokio::test]
async fn select_skips_blocked_profile() {
    let rotator = build_rotator(vec!["win11", "macos14"]);
    rotator.report_failure("win11").await;
    let request = build_request(ProxyStrategy::None, ProfileStrategy::Auto, None);
    for _ in 0..5 {
        let result = rotator.select(&request).await.unwrap();
        assert_eq!(result, "macos14", "should skip blocked win11");
    }
}

#[tokio::test]
async fn select_fails_without_profiles() {
    let rotator = build_rotator(vec![]);
    let request = build_request(ProxyStrategy::None, ProfileStrategy::Auto, None);
    let err = rotator.select(&request).await.unwrap_err();
    assert!(matches!(err, DomainError::Upstream(_)));
}
