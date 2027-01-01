use super::{find_follower_change, format_change, list_top_videos};
use crate::api::shop_tiktok::{TikTokPoint, TikTokVideo};

fn build_point(count: Option<i64>) -> TikTokPoint {
    TikTokPoint {
        found_at: "2026-12-29T05:00:00Z".into(),
        follower_count: count,
    }
}

fn build_video(id: &str, plays: Option<i64>) -> TikTokVideo {
    TikTokVideo {
        id: id.into(),
        play_count: plays,
        ..TikTokVideo::default()
    }
}

#[test]
fn find_change_in_history() {
    let history = [
        build_point(Some(1_000)),
        build_point(None),
        build_point(Some(1_250)),
    ];
    assert_eq!(find_follower_change(&history), Some(250));
    assert_eq!(find_follower_change(&[build_point(Some(10))]), None);
}

#[test]
fn format_signed_change() {
    assert_eq!(format_change(1_250), "+1,250");
    assert_eq!(format_change(-30), "-30");
    assert_eq!(format_change(0), "0");
}

#[test]
fn list_most_played_first() {
    let videos = [
        build_video("a", Some(5)),
        build_video("b", None),
        build_video("c", Some(90)),
    ];
    let ids: Vec<String> = list_top_videos(&videos)
        .into_iter()
        .map(|video| video.id)
        .collect();
    assert_eq!(ids, vec!["c", "a", "b"]);
}
