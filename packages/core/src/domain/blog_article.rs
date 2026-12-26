use super::article::ArticlePart;
use super::media::MediaObject;
use super::post::Post;
use super::post_place::PostPlace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub title: String,
    pub html: String,
    pub picture: Option<MediaObject>,
}

fn encode_html(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    let text = text.replace('>', "&gt;").replace('"', "&quot;");
    text.replace('[', "&#91;").replace(']', "&#93;")
}

fn build_paragraph(text: &str) -> String {
    let lines: Vec<String> = text.trim().lines().map(encode_html).collect();
    format!("<p>{}</p>", lines.join("<br>\n"))
}

fn build_shop_line(post: &Post) -> Option<String> {
    let link = post.product.link.as_deref()?;
    let is_open = link.starts_with("https://") || link.starts_with("http://");
    let title = post.product.title.trim();
    (is_open && !title.is_empty()).then(|| {
        let (link, title) = (encode_html(link), encode_html(title));
        format!("<p><a href=\"{link}\">{title}</a></p>")
    })
}

fn split_title(text: &str) -> (String, String) {
    let (title, rest) = text.trim().split_once('\n').unwrap_or((text.trim(), ""));
    (title.trim().to_string(), rest.trim().to_string())
}

fn build_section(part: &ArticlePart) -> Vec<String> {
    let heading =
        (!part.heading.is_empty()).then(|| format!("<h2>{}</h2>", encode_html(&part.heading)));
    heading
        .into_iter()
        .chain(build_paragraphs(&part.text))
        .collect()
}

fn build_paragraphs(text: &str) -> Vec<String> {
    let parts = text.split("\n\n").filter(|part| !part.trim().is_empty());
    parts.map(build_paragraph).collect()
}

pub fn build_article(post: &Post, picture: Option<MediaObject>) -> Article {
    if post.article.is_some() {
        let parts = post.list_article_parts();
        let parts = parts.iter().flat_map(build_section);
        let parts = parts.chain(build_shop_line(post));
        return Article {
            title: encode_html(&post.words.first_line),
            html: parts.collect::<Vec<String>>().join("\n"),
            picture,
        };
    }
    let words = post.find_place_words(PostPlace::Wordpress);
    let (title, text) = split_title(&words.unwrap_or(&post.words).build_text());
    let parts = build_paragraphs(&text).into_iter();
    let parts = parts.chain(build_shop_line(post));
    Article {
        title: encode_html(&title),
        html: parts.collect::<Vec<String>>().join("\n"),
        picture,
    }
}

#[cfg(test)]
#[path = "blog_article_tests.rs"]
mod tests;
