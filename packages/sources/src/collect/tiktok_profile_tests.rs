use serde_json::json;

use super::{build_url, read_profile};

#[test]
fn build_profile_url() {
    let url = build_url("drinkolipop").expect("a handle must make a URL");
    assert_eq!(url, "https://www.tiktok.com/@drinkolipop");
}

#[test]
fn read_profile_and_videos() {
    let answer = json!({ "itemList": [{
        "id": "7312", "desc": "New flavor", "createTime": 1_766_880_000,
        "video": { "cover": "https://p16.tiktokcdn.com/cover.jpg" },
        "stats": { "playCount": 125_000, "diggCount": 900 }
    }]});
    let extracted = json!({
        "script": { "nickname": "OLIPOP", "is_verified": true, "follower_count": 593_267,
                    "like_count": 4_289_217, "video_count": 1642 },
        "api:https://www.tiktok.com/api/post/item_list/?count=35": answer.to_string(),
    });
    let profile = read_profile(&extracted, "DrinkOlipop").expect("the result must parse");
    let profile = profile.expect("a profile must be found");
    assert_eq!(profile.handle, "drinkolipop");
    assert_eq!(profile.follower_count, Some(593_267));
    assert!(profile.is_verified);
    assert_eq!(profile.videos.len(), 1);
    assert_eq!(profile.videos[0].play_count, Some(125_000));
}

#[test]
fn read_profile_without_videos() {
    let extracted = json!({ "script": { "nickname": "OLIPOP", "follower_count": 10 } });
    let profile = read_profile(&extracted, "drinkolipop").expect("the result must parse");
    assert!(profile.expect("a profile must be found").videos.is_empty());
    let missing = json!({ "script": null });
    assert_eq!(
        read_profile(&missing, "drinkolipop").expect("the result must parse"),
        None
    );
}
