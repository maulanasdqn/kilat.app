use super::*;

#[test]
fn format_name_of_post() {
    let mut post = Post::build_test();
    post.product.title = "House Blend".to_string();
    assert_eq!(post.format_name(), "“House Blend”");
    post.words.first_line = "Fresh\r\nbeans.".to_string();
    assert_eq!(post.format_name(), "“Fresh beans”");
    post.words.first_line =
        "Your coffee was roasted on Monday, and it is in your cup on Thursday".to_string();
    assert_eq!(
        post.format_name(),
        "“Your coffee was roasted on Monday, and it is in…”"
    );
    post.words.first_line = "ü".repeat(60);
    assert_eq!(post.format_name().chars().count(), 51);
}
