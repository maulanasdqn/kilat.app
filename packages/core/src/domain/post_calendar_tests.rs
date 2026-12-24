use super::*;

#[test]
fn build_calendar_file() {
    let mut post = Post::build_test();
    post.words.first_line = "Fresh, on Monday; für Übermorgen ".repeat(4);
    let plan = PostPlan {
        places: vec![PostPlace::Instagram, PostPlace::Facebook, PostPlace::Tiktok],
        goes_out_at: "2026-12-25T23:00:00Z"
            .parse()
            .expect("The moment is not valid."),
        time_zone: "America/New_York".to_string(),
        remind_to: None,
        is_half_day: false,
    };
    let file = build_calendar(&post, (&plan, "https://kilat.test/publish/1"), Utc::now());
    assert!(file.split("\r\n").all(|line| line.len() <= 75));
    let text = file.replace("\r\n ", "");
    assert!(text.contains("DTSTART:20261225T230000Z\r\nDTEND:20261225T231500Z\r\n"));
    assert!(text.contains("SUMMARY:Post on Instagram\\, Facebook and TikTok\r\n"));
    assert!(text.contains("DESCRIPTION:Fresh\\, on Monday\\; für"));
    assert!(text.contains("\\nhttps://kilat.test/publish/1\r\n"));
    assert_eq!(join_place_names(&[PostPlace::Tiktok]), "TikTok");
}

#[test]
fn find_all_last_places() {
    let now = Utc::now();
    let mut post = Post::build_test();
    assert_eq!(post.find_last_places(), None);
    let all = vec![PostPlace::Instagram, PostPlace::Facebook];
    post.plan = Some(PostPlan {
        places: all.clone(),
        goes_out_at: now,
        time_zone: "UTC".to_string(),
        remind_to: None,
        is_half_day: false,
    });
    let half = post.build_posted(PostPlace::Instagram, now);
    assert_eq!(half.find_last_places(), Some((now, all.clone())));
    let later = now + chrono::Duration::hours(1);
    let done = half.build_posted(PostPlace::Facebook, later);
    assert_eq!(done.find_last_places(), Some((later, all)));
}
