use dioxus::prelude::*;

use crate::api::answer_news::AnswerNews;
use crate::api::answer_news::PastAnswer;
use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::api::yes_calls::AskedPost;
use crate::browser::move_to_title;
use crate::browser::scroll_main_to_top;
use crate::views::carousel::ShowCardRow;
use crate::views::create::article::ShowPaper;
use crate::views::create::ShowMovedFiles;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::TITLE;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;
use crate::views::yes::actions::ShowYesActions;
use crate::views::yes::page::AskedStep;
use crate::views::yes::wish::ShowWish;
use crate::views::yes::words::format_made_line;
use crate::views::yes::words::format_place_time;

pub fn show_title() {
    scroll_main_to_top();
    move_to_title();
}

#[component]
pub fn ShowAskedPost(
    row: AskedPost,
    place: String,
    on_step: EventHandler<(AskedPost, AskedStep)>,
    on_past: EventHandler<PastAnswer>,
    children: Element,
) -> Element {
    let first = row.post.clone();
    let mut post = use_signal(|| first);
    let mut is_new = use_signal(|| false);
    let mut is_asking = use_signal(|| false);
    let shown = post();
    let line = format_made_line(&row);
    let asked = row.build_with(shown.clone());
    let save_step = use_callback(move |(post, step): (Post, AskedStep)| {
        on_step.call((row.build_with(post), step));
    });
    let on_news = use_callback(move |news: AnswerNews| {
        let changed = match news {
            AnswerNews::Past(past) => return on_past.call(*past),
            AnswerNews::Words(changed) => *changed,
        };
        post.set(changed);
        is_asking.set(false);
        is_new.set(true);
        show_title();
    });
    if is_asking() {
        return rsx! {
            ShowWish { row: asked, on_news, on_close: move |()| is_asking.set(false), on_sent: move |sent| save_step.call((sent, AskedStep::Sent)) }
        };
    }
    let later = shown.clone();
    rsx! {
        {children}
        ShowAskedHead { place, line, noun: shown.get_noun(), is_new: is_new(), on_later: move |()| save_step.call((later.clone(), AskedStep::Later)) }
        ShowFullPost { post: shown }
        ShowYesActions { row: asked, on_change: move |changed| post.set(changed), on_news, on_ask: move |()| is_asking.set(true), on_given: move |given| save_step.call((given, AskedStep::Given)) }
    }
}

#[component]
fn ShowAskedHead(
    place: String,
    line: Option<String>,
    noun: &'static str,
    is_new: bool,
    on_later: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            div { class: "flex min-w-0 flex-col gap-1",
                ShowOpenBrand {}
                p { class: "text-base font-semibold leading-6 text-foreground", "{place}" }
            }
            button { r#type: "button", class: "-mr-3 min-h-11 shrink-0 cursor-pointer px-3 text-base font-semibold text-foreground hover:underline", onclick: move |_| on_later.call(()), "Later" }
        }
        div { class: "flex flex-col gap-1",
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Can this {noun} go out?" }
            if let Some(line) = line {
                p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
            }
            if is_new {
                p { role: "status", class: "text-base font-semibold leading-6 text-foreground", "The words changed. Read them again" }
            }
        }
    }
}

#[component]
pub fn ShowOpenBrand() -> Element {
    let way = use_post_way();
    if !way.is_link() {
        return rsx! { ShowBrandLine {} };
    }
    let name = way.brand_name.unwrap_or_default();
    rsx! {
        p { class: "text-base font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{name}" }
    }
}

#[component]
fn ShowFullPost(post: Post) -> Element {
    let video = use_post_video(post.id.clone());
    let video = video.filter(|file| file.has_file);
    let has_cards = !post.list_card_paths(None).is_empty();
    rsx! {
        div { class: "flex flex-1 flex-col gap-4",
            if let Some(file) = video {
                ShowVideoFrame { id: post.id.clone(), version: file.id }
            } else if post.is_article() {
                ShowPaper { post: post.clone() }
            } else if has_cards {
                ShowCardRow { post: post.clone() }
            } else if post.has_more_files() {
                ShowMovedFiles { post: post.clone() }
            } else if let Some(image) = post.product.image_source() {
                img { class: "max-h-[40dvh] w-full rounded-lg bg-muted object-contain", src: "{image}", alt: "The picture of the post", referrerpolicy: "no-referrer" }
            }
            if !post.is_article() {
                ShowWords { words: post.words.clone() }
            }
            for row in post.place_words.clone() {
                div { key: "{row.place.get_name()}", class: "flex flex-col gap-2 border-t border-border pt-4",
                    h2 { class: "text-base font-semibold leading-6 text-muted-foreground", "Words for {row.place.get_name()}" }
                    ShowWords { words: row.words }
                }
            }
            p { class: "border-t border-border pt-4 text-base font-semibold leading-6 text-foreground", "{format_place_time(&post)}" }
        }
    }
}

#[component]
fn ShowWords(words: crate::api::post_types::PostWords) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            p { class: "break-words text-xl font-bold leading-7 text-foreground", "{words.first_line}" }
            p { class: "whitespace-pre-line break-words text-base leading-6 text-foreground", "{words.text}" }
            if !words.last_line.is_empty() {
                p { class: "break-words text-base leading-6 text-foreground", "{words.last_line}" }
            }
        }
    }
}
