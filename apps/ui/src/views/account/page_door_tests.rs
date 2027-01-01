use super::*;

const MAIL_PAGES: &str = include_str!("../../../../../packages/core/src/domain/mail_pages.tsv");
const PUBLIC_PAGES: [&str; 9] = [
    "/",
    "/confirm-email",
    "/join",
    "/log-in",
    "/new-password",
    "/reset-password",
    "/sign-up",
    "/stop-emails",
    "/yes",
];

fn read_door(path: &str) -> Option<DoorWords> {
    let route: Route = path.parse().expect("The path has no route.");
    assert!(!matches!(route, Route::NotFound { .. }), "{path}");
    find_door_words(&route)
}

#[test]
fn open_door_of_mails() {
    for page in MAIL_PAGES.lines() {
        let door = read_door(&page.replace("{id}", "a1"));
        assert_eq!(door.is_none(), PUBLIC_PAGES.contains(&page), "{page}");
    }
}

#[test]
fn write_words_of_page() {
    for (path, title) in [
        ("/create/posts/a1", "Log in to see your post"),
        ("/create/posts/a1/check", "Log in to see your post"),
        ("/publish/a1/places", "Log in to see your post"),
        ("/create", "Log in to write your post"),
        ("/create/idea", "Log in to write your post"),
        ("/create/like/a1", "Log in to write your post"),
        ("/publish", "Log in to see your posts"),
        ("/settings/credits/plans", "Log in to see the plans"),
        ("/settings/credits/empty", "Log in to see the plans"),
        ("/settings/credits/payment", "Log in to see your payment"),
        ("/open/a1?to=/create/ad/a2", "Log in to write your post"),
        ("/open/a1?to=/publish/late", "Log in to see your posts"),
        ("/publish/late/each", "Log in to see your posts"),
        ("/open/a1?to=/explorer/ads/a2", "Log in to see what changed"),
        (
            "/open/a1?to=/settings/account/work",
            "Log in to see your settings",
        ),
        ("/settings/brands", "Log in to see your settings"),
        ("/settings/team", "Log in to see your settings"),
        ("/settings/account/step", "Log in to see your settings"),
        ("/results", "Log in to see your results"),
        ("/new-email?token=a1", "Log in to use your new email"),
        ("/welcome", "Log in to start with your website"),
        (
            "/explorer/looking?word=tea&country=US",
            "Log in to see your search",
        ),
    ] {
        assert_eq!(
            read_door(path).map(|door| door.title),
            Some(title),
            "{path}"
        );
    }
}

#[test]
fn open_sign_up_elsewhere() {
    for path in ["/", "/explorer/ads", "/explorer/ads/a1", "/create/ad/a1"] {
        assert_eq!(read_door(path), None, "{path}");
    }
}
