use super::*;

fn format_line(line: &str) -> String {
    let mut post = Post::build_test();
    post.words.first_line = line.to_string();
    post.format_name()
}

#[test]
fn format_name_of_post() {
    let mut post = Post::build_test();
    post.product.title = "House Blend".to_string();
    assert_eq!(post.format_name(), "“House Blend”");
    post.idea = Some("We open at 7".to_string());
    assert_eq!(post.format_name(), "“We open at 7”");
    post.theme = Some("Say when the beans were roasted".to_string());
    assert_eq!(post.format_name(), "“Say when the beans were roasted”");
    assert_eq!(format_line("Fresh\r\nbeans."), "“Fresh beans”");
    let line = "Your coffee was roasted on Monday, and it is in your cup on Thursday";
    assert_eq!(format_line(line), format!("“{line}”"));
    let long = format!("{line}, for the whole week");
    assert_eq!(format_line(&long), format!("“{line}, for the…”"));
    assert_eq!(format_line(&"ü".repeat(90)).chars().count(), 83);
}

#[test]
fn hide_half_negative() {
    let line = "She drinks two cups at 4 PM and wants a coffee from a very small shop that does";
    let text = format!("{line} not keep her awake");
    let name = "“She drinks two cups at 4 PM and wants a coffee from a very small shop that…”";
    assert_eq!(format_line(&text), name);
}
