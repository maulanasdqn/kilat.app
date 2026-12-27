const INLINE_TAGS: [&str; 10] = [
    "b", "strong", "i", "em", "u", "a", "span", "code", "mark", "small",
];
const BLOCK_TAGS: [&str; 7] = ["p", "br", "div", "ul", "ol", "blockquote", "section"];
const HEADING_TAGS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const ITEM_TAG: &str = "li";

fn find_tag_text(tag: &str) -> Option<&'static str> {
    let is_end = tag.starts_with('/');
    let tag = tag.trim_matches('/').to_ascii_lowercase();
    let name = tag.split_whitespace().next()?.trim_end_matches('/');
    match name {
        _ if INLINE_TAGS.contains(&name) => Some(""),
        _ if BLOCK_TAGS.contains(&name) => Some("\n"),
        _ if HEADING_TAGS.contains(&name) && !is_end => Some("\n## "),
        ITEM_TAG if !is_end => Some("\n- "),
        ITEM_TAG => Some("\n"),
        _ if HEADING_TAGS.contains(&name) => Some("\n"),
        _ => None,
    }
}

pub fn remove_html_tags(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((start, after)) = rest.split_once('<') {
        clean.push_str(start);
        let tag = after.split_once('>');
        let found = tag.and_then(|(tag, next)| Some((find_tag_text(tag)?, next)));
        if let Some((text, next)) = found {
            clean.push_str(text);
            rest = next;
        } else {
            clean.push('<');
            rest = after;
        }
    }
    clean.push_str(rest);
    clean
}

#[cfg(test)]
#[path = "html_tags_tests.rs"]
mod tests;
