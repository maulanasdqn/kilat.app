use super::*;

#[test]
fn write_change_news() {
    let rows = [
        (
            PostChange::Shorter,
            "Your post is shorter",
            "change-shorter",
        ),
        (PostChange::Longer, "Your post is longer", MORE),
        (PostChange::Wish, "Your post has new words", MORE),
    ];
    for (change, news, button) in rows {
        assert_eq!(format_change_news(change), news);
        assert_eq!(find_change_button(change), button);
    }
}
