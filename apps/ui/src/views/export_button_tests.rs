use super::*;

#[test]
fn build_path_uses_export() {
    let request = ListRequest {
        base: "/ads/export",
        key: "source",
        source: "meta_ads",
        search: "glow",
        page: 1,
        extra: "sort=running",
    };
    let path = build_list_path(&request);
    assert!(path.starts_with("/ads/export?page=1&"));
    assert!(
        path.contains("source=meta_ads")
            && path.contains("q=glow")
            && path.contains("sort=running")
    );
}
