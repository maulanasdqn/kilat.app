use dioxus::prelude::*;

use crate::api::article_types::ArticlePart;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::views::create::article::article_words::is_unproven;
use crate::views::create::article::article_words::split_marked;
use crate::views::create::article::article_words::ArticlePlace;
use crate::views::text_language::find_text_language;

const PAPER: &str = "flex flex-col gap-4 rounded-lg bg-white p-5 text-[#141414]";
const TAP: &str = "relative -mx-2 flex cursor-pointer flex-col gap-3 rounded-md px-2 py-1 \
    text-left outline-none hover:bg-[#f2f2f2] focus-visible:ring-2 focus-visible:ring-[#141414]";
const MARK: &str = "my-2 block rounded-md bg-[#fdeec2] p-3";
const TITLE: &str = "break-words text-2xl font-bold leading-[1.875rem] tracking-tight";

#[component]
pub fn ShowPaper(
    post: Post,
    #[props(default)] picture: Option<Element>,
    #[props(default)] on_open: Option<EventHandler<ArticlePlace>>,
) -> Element {
    let words = post.build_article_words();
    let lang = find_text_language(&post.words.build_text());
    let image = post.product.image_source().filter(|_| picture.is_none());
    rsx! {
        article { class: PAPER, lang,
            if let Some(picture) = picture {
                {picture}
            }
            if let Some(image) = image {
                img { class: "h-44 w-full rounded-md object-cover", src: "{image}", alt: "The picture of the article", referrerpolicy: "no-referrer" }
            }
            ShowPlace { place: ArticlePlace::Title, label: "Change the title", on_open,
                span { class: TITLE, role: "heading", aria_level: 2, "{words.title}" }
            }
            for (place , part) in words.parts.into_iter().enumerate() {
                ShowPlace { key: "{place}", place: ArticlePlace::Part(place), label: "Change this part", on_open,
                    ShowPart { part, claims: post.claims.clone() }
                }
            }
        }
    }
}

#[component]
fn ShowPlace(
    place: ArticlePlace,
    label: &'static str,
    on_open: Option<EventHandler<ArticlePlace>>,
    children: Element,
) -> Element {
    let Some(on_open) = on_open else {
        return rsx! { div { class: "flex flex-col gap-3", {children} } };
    };
    rsx! {
        button { r#type: "button", class: TAP, onclick: move |_| on_open.call(place),
            {children}
            span { class: "sr-only", "{label}" }
        }
    }
}

#[component]
fn ShowPart(part: ArticlePart, claims: Vec<PostClaim>) -> Element {
    let texts = part.text.split("\n\n").map(str::to_string);
    let texts: Vec<String> = texts.filter(|text| !text.trim().is_empty()).collect();
    rsx! {
        if !part.heading.is_empty() {
            span { class: "break-words text-[1.1875rem] font-bold leading-[1.625rem]", role: "heading", aria_level: 3, "{part.heading}" }
        }
        for text in texts {
            span { class: "whitespace-pre-line break-words text-[1.0625rem] leading-[1.6875rem] text-[#262626]",
                for (text , claim) in split_marked(&text, &claims) {
                    ShowSentence { text, claim }
                }
            }
        }
    }
}

#[component]
fn ShowSentence(text: String, claim: Option<PostClaim>) -> Element {
    let Some(claim) = claim else {
        return rsx! { "{text}" };
    };
    let label = if is_unproven(&claim) {
        "No source"
    } else {
        "Check this"
    };
    rsx! {
        span { class: MARK,
            span { class: "block", "{text}" }
            span { class: "block text-[0.9375rem] font-semibold leading-[1.375rem] text-[#6b4a00]", "{label}" }
        }
    }
}
