use super::*;

#[test]
fn find_post_routes() {
    let is_own = |path: &str| {
        let route: Route = path.parse().expect("The path has no route.");
        is_own_post(&route)
    };
    for path in [
        "/publish/a1",
        "/publish/a1/planned",
        "/publish/a1/places",
        "/create/posts/a1",
        "/create/posts/a1/check",
        "/create/posts/a1/video",
        "/create/posts/a1/video/file",
    ] {
        assert!(is_own(path), "{path}");
    }
    for path in [
        "/",
        "/publish",
        "/publish/review",
        "/create/posts",
        "/explorer/ads/a1",
    ] {
        assert!(!is_own(path), "{path}");
    }
}
