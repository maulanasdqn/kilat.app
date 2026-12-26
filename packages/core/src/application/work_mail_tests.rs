use super::*;

#[test]
fn write_link_to_work() {
    let link = "https://kilat.test/open/a1?to=/settings/account/work";
    let mail = build_work_mail(("you@example.com", link), "Northbeam");
    assert_eq!(mail.subject, "Get all your work from kilat");
    assert!(mail
        .text
        .contains("The work of Northbeam is ready to download"));
    assert!(mail.text.contains(link), "{}", mail.text);
    let plain = build_work_mail(("you@example.com", link), " ");
    assert!(plain.text.contains("Your work is ready to download"));
}
