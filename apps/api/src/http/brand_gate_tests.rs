use super::*;

#[test]
fn stop_only_new_work() {
    assert!(is_post_work(&Method::POST, "/posts"));
    assert!(is_post_work(&Method::PUT, "/posts/1/words"));
    assert!(is_post_work(&Method::POST, "/api/v1/posts/1/plan"));
    assert!(!is_post_work(&Method::GET, "/posts/1"));
    assert!(!is_post_work(&Method::DELETE, "/posts/1/plan"));
    assert!(!is_post_work(&Method::POST, "/posts/1/used"));
    assert!(!is_post_work(&Method::PUT, "/brand"));
}
