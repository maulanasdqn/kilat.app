use super::*;

fn build_plan(granted: i64, credits_left: i64) -> PlanView {
    PlanView {
        plan: PlanKind::Trial,
        ends_at: "2027-01-07T12:00:00Z".to_string(),
        is_over: false,
        granted,
        credits_left,
        posts_left: credits_left / 74,
        work: Vec::new(),
    }
}

#[test]
fn format_credits_as_posts() {
    let some = "148 credits left, about 2 posts";
    assert_eq!(format_credits_left(148, 2), some);
    let one = "1,074 credits left, about 1 post";
    assert_eq!(format_credits_left(1_074, 1), one);
    assert_eq!(format_credits_left(26, 0), "26 credits left");
    assert_eq!(format_credits_left(1, 0), "1 credit left");
}

#[test]
fn format_each_work() {
    let build = |work, count, credits| WorkCredits {
        work,
        count,
        credits,
    };
    let posts = format_work_line(&build(WorkKind::Post, 17, 1_258));
    assert_eq!(posts, ["17 posts", "1,258 credits"]);
    let video = format_work_line(&build(WorkKind::Video, 1, 297));
    assert_eq!(video, ["1 video", "297 credits"]);
}

#[test]
fn count_percent_of_grant() {
    assert_eq!(count_left_percent(&build_plan(2_000, 148)), 7);
    assert_eq!(count_left_percent(&build_plan(0, 0)), 0);
    assert_eq!(count_left_percent(&build_plan(500, 500)), 100);
}

#[test]
fn format_end_of_plan() {
    let open = build_plan(500, 500);
    assert!(format_plan_end(&open).starts_with("It ends on January 7"));
    let over = PlanView {
        is_over: true,
        ..open
    };
    assert!(format_plan_end(&over).starts_with("It ended on January 7"));
}
