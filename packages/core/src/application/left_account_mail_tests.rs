use super::*;

#[test]
fn write_both_roles() {
    let build = |has_brand| {
        let mail = build_left_mail(
            "sam@example.com",
            ("January 24", "https://kilat.test"),
            has_brand,
        );
        mail.text
    };
    assert!(build(true).contains("No planned post goes out, and we send no more emails"));
    assert!(build(false).contains("Your planned posts stay with the team, and we send"));
}
