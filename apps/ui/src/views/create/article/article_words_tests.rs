use serde_json::json;

use super::*;

const LINE: &str = "Beans lose taste in 2 weeks.";

fn build_post() -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House <Blend>", "price": null, "currency": "",
            "image_url": null, "image_key": null, "link": "https://glow.example/p?a=1&b=2" },
        "words": { "first_line": "How old is a bag?", "text": "x", "last_line": "" },
        "claims": [{ "sentence": LINE, "true_sentence": null }],
        "changes_left": 10, "sentence_count": 6, "idea": "Old beans",
        "proofs": [{ "sentence": "3 dates.", "link": "https://glow.example/day" },
            { "sentence": "We roast.", "link": null }],
        "article": { "headings": ["Why"], "known_text": "" },
        "article_view": { "minutes": 3, "parts": [
            { "heading": "", "text": "Look at the day.\n\nIt is there." },
            { "heading": "Why", "text": format!("Air is bad. {LINE} Buy less.") },
        ] },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn split_text_at_claim() {
    let post = build_post();
    let parts = split_marked(
        "Air is bad. Beans lose taste in 2 weeks. Buy less.",
        &post.claims,
    );
    let texts: Vec<&str> = parts.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(texts, ["Air is bad.", LINE, "Buy less."]);
    let marks: Vec<bool> = parts.iter().map(|(_, mark)| mark.is_some()).collect();
    assert_eq!(marks, [false, true, false]);
    assert_eq!(split_marked("Buy less.", &post.claims).len(), 1);
}

#[test]
fn find_part_of_words() {
    let words = build_post().build_article_words();
    assert_eq!(find_place(&words, LINE), ArticlePlace::Part(1));
    assert_eq!(find_place(&words, "the DAY"), ArticlePlace::Part(0));
    assert_eq!(find_place(&words, "bag"), ArticlePlace::Title);
}

#[test]
fn replace_one_part() {
    let words = build_post().build_article_words();
    let changed = ArticlePart {
        heading: "New".to_string(),
        text: "Text".to_string(),
    };
    let title = replace_part(&words, ArticlePlace::Title, &changed);
    assert_eq!((title.title.as_str(), &title.parts), ("New", &words.parts));
    let part = replace_part(&words, ArticlePlace::Part(1), &changed);
    assert_eq!(part.parts, [words.parts[0].clone(), changed]);
}

#[test]
fn list_all_sources() {
    let sources = list_sources(&build_post());
    let names: Vec<&str> = sources.iter().map(|row| row.name.as_str()).collect();
    let wanted = [
        PRODUCT_PAGE,
        OWN_WORDS,
        "Your proof",
        "You said that this is true",
    ];
    assert_eq!(names, wanted);
    assert_eq!(format_source_label(4), "See the 4 sources");
    assert_eq!(format_source_label(1), "See the source");
}

#[test]
fn build_copy_with_links() {
    let copy = build_copy(&build_post());
    assert!(copy
        .html
        .starts_with("<h1>How old is a bag?</h1>\n<p>Look at the day.</p>"));
    assert!(copy.html.contains("<h2>Why</h2>"));
    let link = "<a href=\"https://glow.example/p?a=1&amp;b=2\">House &lt;Blend&gt;</a>";
    assert!(copy.html.contains(link), "{}", copy.html);
    assert!(copy
        .text
        .ends_with("House <Blend>: https://glow.example/p?a=1&b=2"));
}

#[test]
fn format_article_lines() {
    assert_eq!(format_read_time(1), "1 minute to read");
    assert_eq!(format_open_claims(1), "One sentence has no source");
    assert_eq!(format_open_claims(2), "2 sentences have no source");
}

#[test]
fn show_article_offer() {
    let allowance =
        json!({ "posts_left": 3, "monthly_posts": 3, "opens_on": "", "has_articles": true });
    let allowance: Allowance = serde_json::from_value(allowance).expect("It is not valid.");
    let mut post = build_post();
    assert_eq!(list_unproven(&post), [LINE]);
    post.article.view = None;
    assert!(!can_offer_article(&post, Some(&allowance)));
    post.claims.clear();
    assert!(can_offer_article(&post, Some(&allowance)));
    assert!(!can_offer_article(&post, None));
    let article = build_post();
    post.article.view = article.article.view;
    assert!(!can_offer_article(&post, Some(&allowance)));
}
