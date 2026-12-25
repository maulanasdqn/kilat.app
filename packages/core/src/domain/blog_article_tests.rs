use super::*;
use crate::domain::post::{PostProduct, PostWords};

fn build_post() -> Post {
    Post {
        product: PostProduct {
            title: "Decaf & more".to_string(),
            link: Some("https://northbeam.example/p?a=1&b=2".to_string()),
            ..PostProduct::default()
        },
        words: PostWords {
            first_line: "Sleep well".to_string(),
            text: "One <script>.\nTwo.\n\nThree [gallery].".to_string(),
            last_line: "See it today.".to_string(),
        },
        ..Post::default()
    }
}

#[test]
fn build_safe_article() {
    let article = build_article(&build_post(), None);
    assert_eq!(article.title, "Sleep well");
    let wanted = "<p>One &lt;script&gt;.<br>\nTwo.</p>\n<p>Three &#91;gallery&#93;.</p>\n\
        <p>See it today.</p>\n\
        <p><a href=\"https://northbeam.example/p?a=1&amp;b=2\">Decaf &amp; more</a></p>";
    assert_eq!(article.html, wanted);
}

#[test]
fn use_own_words() {
    let words = PostWords::build_plain("My title\n\nMy text");
    let mut post = build_post().build_place_words((PostPlace::Wordpress, words));
    post.product.link = Some("javascript:alert(1)".to_string());
    let article = build_article(&post, None);
    assert_eq!(article.title, "My title");
    assert_eq!(article.html, "<p>My text</p>");
}
