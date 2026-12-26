use super::*;

#[test]
fn write_invite() {
    let link = "https://kilat.test/join?token=one";
    let mail = build_invite_mail("robin@example.com", ("mara@example.com", "Northbeam"), link);
    assert_eq!(mail.subject, "Make posts for Northbeam with kilat");
    assert!(mail.text.contains("mara@example.com wants you in the team"));
    assert!(mail.text.contains(link));
}

#[test]
fn write_end() {
    let mail = build_end_mail("robin@example.com", "Northbeam");
    assert_eq!(mail.subject, "You are not in the team of Northbeam now");
}

#[test]
fn write_join_news() {
    let link = "https://kilat.test/settings/team";
    let mail = build_join_mail("mara@example.com", ("robin@example.com", "Northbeam"), link);
    assert_eq!(mail.subject, "robin@example.com is in your team now");
    assert!(mail
        .text
        .contains("make and plan posts for Northbeam together"));
    assert!(mail.text.contains(link));
}
