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
