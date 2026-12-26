use crate::api::article_types::ArticlePart;
use crate::api::article_types::ArticleWords;
use crate::api::post_types::Allowance;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::api::post_types::PostState;
use crate::api::post_types::WriteStop;
use crate::views::format::format_noun_count;

const PRODUCT_PAGE: &str = "Your product page";
const OWN_WORDS: &str = "Your own words";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArticlePlace {
    Title,
    Part(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleSource {
    pub name: String,
    pub detail: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleCopy {
    pub text: String,
    pub html: String,
}

pub fn is_unproven(claim: &PostClaim) -> bool {
    !claim.is_own && !claim.needs_link && claim.price.is_none()
}

pub fn split_marked(text: &str, claims: &[PostClaim]) -> Vec<(String, Option<PostClaim>)> {
    let mut parts = vec![(text.to_string(), None)];
    for claim in claims {
        parts = parts
            .into_iter()
            .flat_map(|part| split_part(part, claim))
            .collect();
    }
    parts.retain(|(text, _)| !text.trim().is_empty());
    parts
}

fn split_part(
    (text, mark): (String, Option<PostClaim>),
    claim: &PostClaim,
) -> Vec<(String, Option<PostClaim>)> {
    let found = text.split_once(claim.sentence.as_str());
    let Some((before, after)) = found.filter(|_| mark.is_none() && !claim.sentence.is_empty())
    else {
        return vec![(text, mark)];
    };
    vec![
        (before.trim_end().to_string(), None),
        (claim.sentence.clone(), Some(claim.clone())),
        (after.trim_start().to_string(), None),
    ]
}

pub fn find_place(words: &ArticleWords, wanted: &str) -> ArticlePlace {
    let wanted = wanted.to_lowercase();
    let has_wanted = |part: &ArticlePart| {
        let text = format!("{}\n{}", part.heading, part.text);
        text.to_lowercase().contains(&wanted)
    };
    let found = words.parts.iter().position(has_wanted);
    found.map_or(ArticlePlace::Title, ArticlePlace::Part)
}

pub fn replace_part(
    words: &ArticleWords,
    place: ArticlePlace,
    changed: &ArticlePart,
) -> ArticleWords {
    let mut words = words.clone();
    match place {
        ArticlePlace::Title => words.title.clone_from(&changed.heading),
        ArticlePlace::Part(place) => {
            if let Some(part) = words.parts.get_mut(place) {
                part.clone_from(changed);
            }
        }
    }
    words
}

pub fn list_sources(post: &Post) -> Vec<ArticleSource> {
    let mut sources = Vec::new();
    if let Some(link) = &post.product.link {
        sources.push(ArticleSource {
            name: PRODUCT_PAGE.to_string(),
            detail: post.product.title.clone(),
            link: Some(link.clone()),
        });
    }
    let idea = post.article.idea.iter().filter(|idea| !idea.is_empty());
    sources.extend(idea.map(|idea| ArticleSource {
        name: OWN_WORDS.to_string(),
        detail: idea.clone(),
        link: None,
    }));
    sources.extend(post.article.proofs.iter().map(|proof| ArticleSource {
        name: if proof.link.is_some() {
            "Your proof".to_string()
        } else {
            "You said that this is true".to_string()
        },
        detail: proof.sentence.clone(),
        link: proof.link.clone(),
    }));
    sources
}

pub fn format_source_label(count: usize) -> String {
    match count {
        1 => "See the source".to_string(),
        _ => format!("See the {count} sources"),
    }
}

pub fn format_read_time(minutes: usize) -> String {
    let count = i64::try_from(minutes).unwrap_or(1);
    format!("{} to read", format_noun_count(count, "minute"))
}

pub fn format_open_claims(count: usize) -> String {
    match count {
        1 => "One sentence has no source".to_string(),
        _ => format!("{count} sentences have no source"),
    }
}

pub fn can_offer_article(post: &Post, allowance: Option<&Allowance>) -> bool {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    let must_confirm = credits.is_some_and(|credits| credits.stop == Some(WriteStop::Email));
    let is_whole = post.state == PostState::Ready && post.claims.is_empty();
    let is_free = post.plan.is_none() && post.moved.is_none() && !post.is_article();
    let has_articles = allowance.is_some_and(|allowance| allowance.has_articles);
    has_articles && is_whole && is_free && !must_confirm
}

pub fn list_unproven(post: &Post) -> Vec<String> {
    let claims = post.claims.iter().filter(|claim| is_unproven(claim));
    claims.map(|claim| claim.sentence.clone()).collect()
}

pub fn format_article_label(label: &str, allowance: Option<&Allowance>) -> String {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    credits.map_or_else(
        || label.to_string(),
        |credits| format!("{label}, {}", format_noun_count(credits.article, "credit")),
    )
}

fn encode_html(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    text.replace('>', "&gt;").replace('"', "&quot;")
}

fn list_paragraphs(text: &str) -> impl Iterator<Item = &str> {
    let parts = text.split("\n\n").map(str::trim);
    parts.filter(|part| !part.is_empty())
}

pub fn build_copy(post: &Post) -> ArticleCopy {
    let words = post.build_article_words();
    let mut texts = vec![words.title.clone()];
    let mut lines = vec![format!("<h1>{}</h1>", encode_html(&words.title))];
    for part in &words.parts {
        if !part.heading.is_empty() {
            texts.push(part.heading.clone());
            lines.push(format!("<h2>{}</h2>", encode_html(&part.heading)));
        }
        for text in list_paragraphs(&part.text) {
            texts.push(text.to_string());
            lines.push(format!(
                "<p>{}</p>",
                encode_html(text).replace('\n', "<br>")
            ));
        }
    }
    if let Some(link) = &post.product.link {
        let (name, link) = (&post.product.title, link);
        texts.push(format!("{name}: {link}"));
        let (name, link) = (encode_html(name), encode_html(link));
        lines.push(format!("<p><a href=\"{link}\">{name}</a></p>"));
    }
    ArticleCopy {
        text: texts.join("\n\n"),
        html: lines.join("\n"),
    }
}

#[cfg(test)]
#[path = "article_words_tests.rs"]
mod tests;
