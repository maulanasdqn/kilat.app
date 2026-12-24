use super::*;

#[test]
fn find_starts_ignore_case() {
    assert_eq!(find_match_starts("<Div><div>", "DIV"), vec![1, 6]);
}

#[test]
fn find_starts_without_needle() {
    assert_eq!(find_match_starts("<p>", ""), Vec::<usize>::new());
}

#[test]
fn find_starts_keep_offsets() {
    let html = "é<TITLE>";
    let starts = find_match_starts(html, "title");
    assert_eq!(starts, vec![3]);
    assert_eq!(&html[starts[0]..starts[0] + 5], "TITLE");
}

#[test]
fn build_pieces_keep_text() {
    let pieces = build_pieces("a<B>c", 3, &[1]);
    let expected = vec![
        HtmlPiece::Plain("a".to_string()),
        HtmlPiece::Match(0, "<B>".to_string()),
        HtmlPiece::Plain("c".to_string()),
    ];
    assert_eq!(pieces, expected);
}

#[test]
fn get_step_target_wraps() {
    assert_eq!(get_step_target(2, 3, true), 0);
    assert_eq!(get_step_target(0, 3, false), 2);
    assert_eq!(get_step_target(0, 0, true), 0);
}
