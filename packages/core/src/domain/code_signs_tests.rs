use super::*;

fn build_part(heading: &str, text: &str) -> ArticlePart {
    ArticlePart {
        heading: heading.to_string(),
        text: text.to_string(),
    }
}

fn read_clean(title: &str, parts: Vec<ArticlePart>) -> ArticleWords {
    let title = title.to_string();
    let words = ArticleWords { title, parts }.remove_code_signs();
    words.build_clean().expect("The article is not valid.")
}

#[test]
fn split_text_at_headings() {
    let text = "# Fresh beans\n\nLook at the **day**.\n\n## Why it matters\nOld beans taste flat.\n---\nA new bag smells.";
    let words = read_clean("# Fresh beans", vec![build_part("", text)]);
    assert_eq!(words.title, "Fresh beans");
    let wanted = [
        build_part("", "Look at the day."),
        build_part(
            "Why it matters",
            "Old beans taste flat.\n\nA new bag smells.",
        ),
    ];
    assert_eq!(words.parts, wanted);
}

#[test]
fn remove_list_signs() {
    let text = "Do this:\n- Open the *bag*, now\n* Smell it\n\u{2022} Use `one` spoon";
    let words = read_clean("Beans", vec![build_part("### 3 steps ###", text)]);
    let wanted = "Do this:\n\nOpen the bag, now\n\nSmell it\n\nUse one spoon";
    assert_eq!(words.parts, [build_part("3 steps", wanted)]);
}

#[test]
fn use_plain_text_unchanged() {
    let text = "The #1 bag - 5 * 3 or 5*3 cups.\nA well-known roast.\n\n1. Wait";
    let words = read_clean("Is it #1?", vec![build_part("A - B", text)]);
    assert_eq!(words.title, "Is it #1?");
    assert_eq!(words.parts, [build_part("A - B", text)]);
}

#[test]
fn remove_html_of_article() {
    let text = "<p>A <b>fresh</b> bag.</p><h3>Why</h3><ul><li>Smell it</li></ul>";
    let words = read_clean(
        "<h1>Fresh beans</h1>",
        vec![build_part("<b>Look</b>", text)],
    );
    assert_eq!(words.title, "Fresh beans");
    let wanted = [
        build_part("Look", "A fresh bag."),
        build_part("Why", "Smell it"),
    ];
    assert_eq!(words.parts, wanted);
}

#[test]
fn accept_eight_parts() {
    let text = "One.\n## Two\nThree.";
    let parts = vec![build_part("Part", text); MAX_PARTS - 1];
    let words = read_clean("Beans", parts);
    assert_eq!(words.parts.len(), MAX_PARTS);
    assert_eq!(words.parts[1], build_part("Two", "Three."));
    assert_eq!(words.parts[2].text, "One.\n\nTwo\nThree.");
}
