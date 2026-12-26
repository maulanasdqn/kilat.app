use serde_json::json;

use super::*;

fn build_plan(credits_left: i64, posts_left: i64) -> PlanView {
    serde_json::from_value(json!({
        "plan": "trial", "ends_at": "2027-01-26T12:00:00Z", "is_over": false, "granted": 500,
        "credits_left": credits_left, "posts_left": posts_left, "work": [],
        "post_credits": 74, "carousel_credits": 90, "can_pay": true
    }))
    .expect("The plan is not valid.")
}

#[test]
fn format_title_for_ideas() {
    let ideas = StoppedWork::find(4, String::new());
    let title = ideas.format_title(&build_plan(8, 0));
    assert_eq!(title, "You have 8 credits for 4 ideas");
    let plan = build_plan(150, 2);
    assert!(ideas.is_stopped(&plan) && !StoppedWork::Ideas(2).is_stopped(&plan));
    let title = "You have 150 credits, about 2 posts";
    assert_eq!(ideas.format_title(&plan), title);
    assert_eq!(ideas.find_page(), Route::WeekIdeas {});
}

#[test]
fn format_title_for_carousel() {
    let work = StoppedWork::find(0, "p1".to_string());
    let plan = build_plan(80, 1);
    assert!(work.is_stopped(&plan) && !StoppedWork::Ideas(0).is_stopped(&plan));
    let title = "This carousel needs 90 credits. You have 80";
    assert_eq!(work.format_title(&plan), title);
    let id = "p1".to_string();
    assert_eq!(work.find_page(), Route::PostPage { id });
    assert!(!work.is_stopped(&build_plan(90, 1)));
}

#[test]
fn format_title_for_weekly() {
    let work = StoppedWork::find(3, WEEKLY.to_string());
    let title = "Your posts of the week need 222 credits. You have 50";
    assert_eq!(work.format_title(&build_plan(50, 0)), title);
    let title = "Your posts of the week need 222 credits. You have 150";
    assert_eq!(work.format_title(&build_plan(150, 2)), title);
    assert_eq!(work.build_paid().find_page(), Route::Weekly {});
}

#[test]
fn use_title_of_end() {
    let mut plan = build_plan(400, 0);
    plan.is_over = true;
    let work = StoppedWork::Carousel("p1".to_string());
    assert!(work.is_stopped(&plan));
    assert_eq!(work.format_title(&plan), "Your trial ended");
}

#[test]
fn find_page_after_payment() {
    let find = |posts, post: &str| StoppedWork::find(posts, post.to_string()).build_paid();
    assert_eq!(find(0, "p1"), PaidWork::Post("p1".to_string()));
    assert_eq!(find(4, "").find_page(), Route::WeekIdeas {});
    assert_eq!(find(0, "").find_page(), Route::Credits {});
    assert_eq!(PaidWork::build(true).find_page(), Route::NewBrand {});
    let id = "p1".to_string();
    assert_eq!(
        PaidWork::Post("p1".to_string()).find_page(),
        Route::PostPage { id }
    );
}

#[test]
fn format_title_for_writing() {
    let work = StoppedWork::find(1, WRITING.to_string());
    let title = "Your post needs 74 credits. You have 14";
    assert_eq!(work.format_title(&build_plan(14, 0)), title);
    assert_eq!(work.build_paid().find_page(), Route::WeekWriting {});
    let work = StoppedWork::find(0, WRITING.to_string());
    let line = "Your ideas stay here. Only the owner can get more credits";
    assert_eq!(work.format_team_line(), line);
}
