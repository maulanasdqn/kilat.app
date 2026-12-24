use super::*;

const NEW_YORK: Tz = chrono_tz::America::New_York;
const BERLIN: Tz = chrono_tz::Europe::Berlin;

fn read_moment(text: &str) -> DateTime<Utc> {
    text.parse().expect("The moment is not valid.")
}

fn build_plan(moment: &str) -> PostPlan {
    PostPlan {
        places: vec![PostPlace::Instagram, PostPlace::Tiktok],
        goes_out_at: read_moment(moment),
        time_zone: NEW_YORK.name().to_string(),
        remind_to: None,
        is_half_day: false,
    }
}

#[test]
fn format_clock_of_phone() {
    let mut plan = build_plan("2026-12-25T23:00:00Z");
    assert_eq!(plan.format_clock(), "18:00");
    plan.is_half_day = true;
    assert_eq!(plan.format_clock(), "6:00 PM");
    plan.goes_out_at = read_moment("2026-12-25T14:05:00Z");
    assert_eq!(plan.format_clock(), "9:05 AM");
}

#[test]
fn find_next_free_day() {
    let now = read_moment("2026-12-25T02:00:00Z");
    let find = |planned: &[DateTime<Utc>]| {
        let found = find_plan_moment(&PlanTime::Next, (NEW_YORK, now), planned);
        found.expect("The plan has no moment.")
    };
    assert_eq!(find(&[]), read_moment("2026-12-25T23:00:00Z"));
    let morning = read_moment("2026-12-25T14:30:00Z");
    assert_eq!(find(&[morning]), read_moment("2026-12-26T14:30:00Z"));
}

#[test]
fn build_moment_from_words() {
    let now = read_moment("2027-03-13T12:00:00Z");
    let find = |date: &str, time: &str| {
        let date = date.parse().expect("The date is not valid.");
        let time = PlanTime::At {
            date,
            time: time.to_string(),
        };
        find_plan_moment(&time, (NEW_YORK, now), &[])
    };
    let read = |date, time| find(date, time).expect("The time is not valid.");
    assert_eq!(
        read("2027-03-13", "18:00"),
        read_moment("2027-03-13T23:00:00Z")
    );
    assert_eq!(
        read("2027-03-14", "18:00"),
        read_moment("2027-03-14T22:00:00Z")
    );
    assert_eq!(
        read("2027-03-14", "02:30"),
        read_moment("2027-03-14T07:30:00Z")
    );
    for (date, time) in [
        ("2027-03-12", "18:00"),
        ("2028-05-01", "18:00"),
        ("2027-03-14", "6 pm"),
    ] {
        assert!(find(date, time).is_err(), "{date} {time}");
    }
}

#[test]
fn move_plan_to_zone() {
    let plan = build_plan("2026-12-25T23:00:00Z");
    let now = read_moment("2026-12-22T23:00:00Z");
    let local = plan.build_local(now);
    assert_eq!(
        (local.day.as_str(), local.time.as_str()),
        ("Friday", "18:00")
    );
    assert_eq!(local.zone_name, "New York");
    let read_day = |moment| plan.build_local(read_moment(moment)).day;
    assert_eq!(read_day("2026-12-25T23:30:00Z"), "today");
    assert_eq!(read_day("2026-12-25T04:00:00Z"), "tomorrow");
    assert_eq!(read_day("2026-12-26T12:00:00Z"), "yesterday");
    assert_eq!(read_day("2026-12-01T12:00:00Z"), "December 25");
    let moved = plan.build_moved(BERLIN);
    assert_eq!(moved.goes_out_at, read_moment("2026-12-25T17:00:00Z"));
    assert_eq!(moved.build_local(now).time, "18:00");
    assert!(parse_zone("Europe/Nowhere").is_err());
}

#[test]
fn save_each_posted_place() {
    let now = Utc::now();
    let post = Post {
        plan: Some(build_plan("2026-12-25T23:00:00Z")),
        ..Post::build_test()
    };
    let first = post.build_posted(PostPlace::Instagram, now);
    let left = first.plan.as_ref().map(|plan| plan.places.clone());
    assert_eq!(left, Some(vec![PostPlace::Tiktok]));
    let second = first.build_posted(PostPlace::Tiktok, now);
    assert_eq!((second.plan, second.posted.len()), (None, 2));
    assert_eq!(second.used_at, Some(now));
}
