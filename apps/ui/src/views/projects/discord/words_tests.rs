use super::*;

fn build_request(minutes_ago: i64) -> DiscordRequest {
    DiscordRequest {
        id: "one".into(),
        text: "Any decaf?".into(),
        link: "https://discord.com/channels/11/22/33".into(),
        server: Some("Coffee Makers Club".into()),
        channel: Some("where-to-buy".into()),
        written_at: "2027-01-01T10:00:00Z".into(),
        minutes_ago,
        answered_at: None,
    }
}

#[test]
fn format_place_with_time() {
    let mut request = build_request(125);
    assert_eq!(format_place(&request), "# where-to-buy, 2 hours ago");
    request.channel = None;
    assert_eq!(format_place(&request), "2 hours ago");
    request.server = None;
    assert_eq!(get_server_name(&request), "A Discord server");
}

#[test]
fn count_open_requests() {
    let (first, mut second) = (build_request(1), build_request(2));
    assert_eq!(format_title(&[]), "No requests yet");
    let both = [first.clone(), second.clone()];
    assert_eq!(format_title(&both), "2 requests to answer");
    second.answered_at = Some("2027-01-01T11:00:00Z".into());
    let both = [first, second.clone()];
    assert_eq!(format_title(&both), "1 request to answer");
    assert_eq!(format_title(&[second]), "You answered all requests");
}
