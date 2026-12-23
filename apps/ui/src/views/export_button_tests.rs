use super::*;

#[test]
fn export_path_uses_the_export_route() {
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
