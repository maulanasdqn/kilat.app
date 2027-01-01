use super::super::post_mail::tests::{build_letter, build_row, read_moment};
use super::*;
use crate::domain::due_card::tests::build_due;
use crate::domain::post_waiting::PostTask;

fn build_brand(brand: &str, posts: Vec<WaitingPost>) -> BrandPosts {
    BrandPosts {
        brand: brand.to_string(),
        posts,
    }
}

fn build_mail(brands: &[BrandPosts]) -> Option<Mail> {
    let now = read_moment("2026-12-25T14:00:00Z");
    build_letter("").build_daily_mail((brands, &[]), now)
}

#[test]
fn format_each_post() {
    let rows = vec![
        build_row(PostTask::Today, "Fresh beans"),
        build_row(PostTask::Plan, "Gift\nbox"),
        build_row(PostTask::Write, ""),
    ];
    let mail = build_mail(&[build_brand("", rows)]).expect("There is no email.");
    assert_eq!(mail.subject, "“Fresh beans” and 2 more posts need you");
    let wanted = "3 posts need you\n\nFresh beans\nPlanned for today at 6:00 PM. Post it on \
                  Instagram\nSee the picture and the words:\nhttps://kilat.test/publish/";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    let wanted = "Gift box\nFinished, but it has no time yet\nPlan it:\n\
                  https://kilat.test/create/posts/";
    assert!(mail.text.contains(wanted), "{}", mail.text);
    assert_eq!(build_mail(&[]), None);
    assert_eq!(build_mail(&[build_brand("Northbeam", Vec::new())]), None);
    let many = vec![build_row(PostTask::Plan, "Beans"); 12];
    let text = build_mail(&[build_brand("", many)]).map(|mail| mail.text);
    assert!(text.is_some_and(|text| text.contains("And 2 more posts\n")));
}

#[test]
fn write_brand_of_post() {
    let beans = vec![build_row(PostTask::Plan, "Fresh beans")];
    let jar = vec![build_row(PostTask::Plan, "Your week")];
    let quiet = build_brand("Tally Jar", Vec::new());
    let mail = build_mail(&[build_brand("Northbeam", beans.clone()), quiet]);
    let mail = mail.expect("There is no email.");
    assert_eq!(mail.subject, "Northbeam: “Fresh beans” needs you");
    assert!(!mail.text.contains("Northbeam."), "{}", mail.text);
    let mut brands = vec![
        build_brand("Northbeam", beans),
        build_brand("Tally Jar", jar.clone()),
    ];
    let mail = build_mail(&brands).expect("There is no email.");
    assert_eq!(mail.subject, "Northbeam and Tally Jar: 2 posts need you");
    let wanted = "Your week\nTally Jar. Finished, but it has no time yet";
    assert!(mail.text.contains(wanted), "{}", mail.text);
    brands.push(build_brand("Quickforge", jar));
    let mail = build_mail(&brands).expect("There is no email.");
    assert_eq!(
        mail.subject,
        "Northbeam and 2 more brands: 3 posts need you"
    );
}

#[test]
fn show_each_brand() {
    let many = vec![build_row(PostTask::Plan, "Beans"); 14];
    let one = vec![build_row(PostTask::Plan, "Your week")];
    let mut brands = vec![
        build_brand("Northbeam", many.clone()),
        build_brand("Tally Jar", one),
        build_brand("Quickforge", many),
    ];
    let count = |mail: &Mail, name: &str| mail.text.matches(&format!("{name}. ")).count();
    let mail = build_mail(&brands).expect("There is no email.");
    let counts = ["Northbeam", "Tally Jar", "Quickforge"].map(|name| count(&mail, name));
    assert_eq!(counts, [8, 1, 1]);
    assert!(mail.text.contains("And 19 more posts\n"), "{}", mail.text);
    brands.swap(0, 1);
    let mail = build_mail(&brands).expect("There is no email.");
    let counts = ["Tally Jar", "Northbeam", "Quickforge"].map(|name| count(&mail, name));
    assert_eq!(counts, [1, 8, 1]);
}

#[test]
fn write_cards_of_today() {
    let build = |title, late| build_due((title, 1), late, 6);
    let cards = [build("Harbor View Inn", 2), build("Fern Hotel", 0)];
    let cards: Vec<DueCard> = cards.into_iter().flatten().collect();
    let now = read_moment("2026-12-28T14:00:00Z");
    let letter = build_letter("");
    let mail = letter.build_daily_mail((&[], &cards), now);
    let mail = mail.expect("There is no email.");
    let wanted = "Harbor View Inn and 1 more card need you today";
    assert_eq!(mail.subject, wanted);
    let wanted = "2 cards need you today\n\nHarbor View Inn\n2 days late. \
                  You emailed them 6 days ago\nOpen the card:\nhttps://kilat.test/projects/";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    let posts = [build_brand("", vec![build_row(PostTask::Plan, "Beans")])];
    let mail = letter.build_daily_mail((&posts, &cards), now);
    assert_eq!(
        mail.map(|mail| mail.subject).as_deref(),
        Some("1 post and 2 cards need you")
    );
}

#[test]
fn build_rows_for_monday() {
    let now = read_moment("2026-12-28T14:00:00Z");
    let letter = build_letter("Northbeam");
    let build = |brands: &[BrandPosts]| {
        let parts = letter.build_need_parts((brands, &[]), now);
        MailPage::default().add_parts(parts).write_text()
    };
    let plan = || vec![build_row(PostTask::Plan, "Your week")];
    let own = build_brand("Northbeam", plan());
    let text = build(std::slice::from_ref(&own));
    let wanted = "1 post needs you\n\nYour week\nFinished, but it has no time yet\nPlan it:";
    assert!(text.starts_with(wanted), "{text}");
    let text = build(&[build_brand("Tally Jar", plan())]);
    assert!(text.contains("Tally Jar. Finished"), "{text}");
    let text = build(&[own, build_brand("Tally Jar", plan())]);
    assert!(text.contains("Northbeam. Finished"), "{text}");
    let none = letter.build_need_parts((&[build_brand("Tally Jar", Vec::new())], &[]), now);
    assert_eq!(none, []);
}
