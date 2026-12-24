use crate::domain::entity::*;
use crate::domain::error::DomainError;

use super::test_helpers::*;

#[tokio::test]
async fn select_proxy_none() {
    let selector = build_selector(vec![build_carrier("tmobile", "US", true)]);
    let request = build_request(ProxyStrategy::None, ProfileStrategy::Auto, None);
    let result = selector.select(&request).await.unwrap();
    assert!(result.is_none());
}

#[tokio::test]
async fn select_carrier_proxy_url() {
    let selector = build_selector(vec![build_carrier("tmobile", "US", true)]);
    let request = build_request(
        ProxyStrategy::Carrier {
            name: "tmobile".into(),
        },
        ProfileStrategy::Auto,
        None,
    );
    let url = selector.select(&request).await.unwrap().unwrap();
    assert!(url.starts_with("socks5://tmobile-"));
    assert!(url.contains(":secret@proxy.local:1080"));
}

#[tokio::test]
async fn select_unknown_carrier_fails() {
    let selector = build_selector(vec![build_carrier("tmobile", "US", true)]);
    let request = build_request(
        ProxyStrategy::Carrier {
            name: "verizon".into(),
        },
        ProfileStrategy::Auto,
        None,
    );
    let err = selector.select(&request).await.unwrap_err();
    assert!(matches!(err, DomainError::NotFound(_)));
}

#[tokio::test]
async fn select_offline_carrier_fails() {
    let selector = build_selector(vec![build_carrier("tmobile", "US", false)]);
    let request = build_request(
        ProxyStrategy::Carrier {
            name: "tmobile".into(),
        },
        ProfileStrategy::Auto,
        None,
    );
    let err = selector.select(&request).await.unwrap_err();
    assert!(matches!(err, DomainError::Upstream(_)));
}

#[tokio::test]
async fn select_prefers_geo_match() {
    let selector = build_selector(vec![
        build_carrier("vodafone", "DE", true),
        build_carrier("tmobile", "US", true),
    ]);
    let request = build_request(ProxyStrategy::Auto, ProfileStrategy::Auto, Some("US"));
    let url = selector.select(&request).await.unwrap().unwrap();
    assert!(url.starts_with("socks5://tmobile-"));
}

#[tokio::test]
async fn select_offline_returns_none() {
    let selector = build_selector(vec![
        build_carrier("tmobile", "US", false),
        build_carrier("vodafone", "DE", false),
    ]);
    let request = build_request(ProxyStrategy::Auto, ProfileStrategy::Auto, None);
    let result = selector.select(&request).await.unwrap();
    assert!(result.is_none());
}

#[tokio::test]
async fn select_avoids_failed_carrier() {
    let selector = build_selector(vec![
        build_carrier("tmobile", "US", true),
        build_carrier("att", "US", true),
    ]);
    for _ in 0..20 {
        selector
            .report_failure("socks5://tmobile-some-uuid:secret@proxy.local:1080")
            .await;
    }
    let request = build_request(ProxyStrategy::Auto, ProfileStrategy::Auto, None);
    let mut att_count = 0;
    for _ in 0..10 {
        let url = selector.select(&request).await.unwrap().unwrap();
        if url.starts_with("socks5://att-") {
            att_count += 1;
        }
    }
    assert!(
        att_count >= 8,
        "should strongly prefer att over failed tmobile, att picked {att_count}/10"
    );
}
