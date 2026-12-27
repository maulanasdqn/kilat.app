use super::*;

#[test]
fn remove_tags_of_text() {
    let find = |text: &str| remove_html_tags(text);
    assert_eq!(find("A <b>fresh</b> <EM>bag</EM>."), "A fresh bag.");
    let link = "See <a href=\"https://a.example\">our beans</a> now";
    assert_eq!(find(link), "See our beans now");
    assert_eq!(find("One<br/>Two<br />Three"), "One\nTwo\nThree");
    assert_eq!(find("<h2>Why</h2><p>Old</p>"), "\n## Why\n\nOld\n");
    assert_eq!(find("<li>Smell it</li>"), "\n- Smell it\n");
}

#[test]
fn hold_plain_signs() {
    for text in ["3 < 5 and 7 > 2", "a <3 b", "<you> decide", "I <", "<>"] {
        assert_eq!(remove_html_tags(text), text);
    }
}
