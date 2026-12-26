use super::*;

fn write_text(trial_days: Option<i64>) -> String {
    let link = "https://kilat.test/sign-up".to_string();
    let mail = build_launch_mail("ana@example.com", link, trial_days);
    assert_eq!(mail.to, "ana@example.com");
    assert_eq!(mail.subject, "kilat is open");
    mail.text
}

#[test]
fn write_launch_mail() {
    let text = "kilat is open\n\n\
        You asked us to tell you. See the ads that last in your market, \
        and post your own version today\n\n\
        Start now:\nhttps://kilat.test/sign-up\n\n\
        14 days free. No card\n\n\
        This is the only email. We delete your address now\n";
    assert_eq!(write_text(Some(14)), text);
}

#[test]
fn write_closed_plans() {
    let text = write_text(None);
    assert!(text.contains("sign-up\n\nNo card\n"), "{text}");
}
