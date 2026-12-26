use super::*;

const ID: &str = "39811552-52b0-4d63-ac11-1ed4b6a963f0";

fn find(address: &str) -> String {
    let (path, query) = address.split_once('?').unwrap_or((address, ""));
    find_new_page(path, query).to_string()
}

#[test]
fn find_page_of_draft() {
    let post = format!("/create/posts/{ID}");
    assert_eq!(find(&format!("/app/studio/{ID}")), post);
    assert_eq!(find(&format!("/app/first-post/{ID}/")), post);
    assert_eq!(find(&format!("/app/post/{ID}")), format!("/publish/{ID}"));
    assert_eq!(find("/app/studio/..%2Fsettings"), "/create");
    assert_eq!(find("/app/post/wrong"), "/publish");
    assert_eq!(find("/app/create?tab=drafts"), "/create");
}

#[test]
fn find_page_of_place() {
    for (old, new) in [
        ("", "/"),
        ("/", "/"),
        ("/blog/any-title/", "/"),
        ("/privacy/", "/privacy"),
        ("/data-deletion/", "/privacy"),
        ("/terms/", "/terms"),
        ("/app", "/"),
        ("/app/dashboard", "/"),
        ("/app/calendar", "/publish"),
        ("/app/approvals", "/waiting"),
        ("/app/settings?tab=billing", "/settings/credits"),
        ("/app/settings?tab=channels", "/settings"),
        ("/app/account", "/settings/account"),
        ("/app/login", "/log-in"),
        ("/app/admin/costs", "/"),
    ] {
        assert_eq!(find(old), new, "{old}");
    }
    assert!(find("/app/analytics").starts_with("/results"));
    assert!(find(&format!("/app/discover/{ID}")).starts_with("/explorer/ads"));
    assert!(find("/app/register").starts_with("/sign-up"));
}
