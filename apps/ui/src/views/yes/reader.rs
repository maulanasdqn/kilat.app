use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::yes_calls::save_yes;
use crate::api::yes_calls::AskedPost;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::ShowCardRow;
use crate::views::create::use_price_turn;
use crate::views::create::ShowMovedFiles;
use crate::views::create::ShowPriceButton;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::find_problem_page;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::video::use_post_video;
use crate::views::video::ShowVideoFrame;
use crate::views::yes::page::AskedStep;
use crate::views::yes::wish::ShowWish;
use crate::views::yes::words::format_place_time;

#[component]
pub fn ShowAskedPost(
    first: Post,
    planner: Option<String>,
    place: String,
    on_step: EventHandler<(AskedPost, AskedStep)>,
    children: Element,
) -> Element {
    let mut post = use_signal(|| first);
    let mut is_asking = use_signal(|| false);
    let shown = post();
    let made_by = planner.clone();
    let save_step = use_callback(move |(post, step): (Post, AskedStep)| {
        let planner = made_by.clone();
        on_step.call((AskedPost { post, planner }, step));
    });
    if is_asking() {
        return rsx! {
            ShowWish { post: shown, planner, on_close: move |()| is_asking.set(false), on_sent: move |sent| save_step.call((sent, AskedStep::Sent)) }
        };
    }
    let later = shown.clone();
    rsx! {
        {children}
        div { class: "flex items-center justify-between gap-4",
            div { class: "flex min-w-0 flex-col gap-1",
                ShowBrandLine {}
                p { class: "text-base font-semibold leading-6 text-foreground", "{place}" }
            }
            button { r#type: "button", class: "-mr-3 min-h-11 shrink-0 cursor-pointer px-3 text-base font-semibold text-foreground hover:underline", onclick: move |_| save_step.call((later.clone(), AskedStep::Later)), "Later" }
        }
        div { class: "flex flex-col gap-1",
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Can this post go out?" }
            if let Some(planner) = planner {
                p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{planner} made it" }
            }
        }
        ShowFullPost { post: shown.clone() }
        ShowYesActions { post: shown, on_change: move |changed| post.set(changed), on_ask: move |()| is_asking.set(true), on_given: move |given| save_step.call((given, AskedStep::Given)) }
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
            } else if has_cards {
                ShowCardRow { post: post.clone() }
            } else if post.has_more_files() {
                ShowMovedFiles { post: post.clone() }
            } else if let Some(image) = post.product.image_source() {
                img { class: "max-h-[40dvh] w-full rounded-lg bg-muted object-contain", src: "{image}", alt: "The picture of the post", referrerpolicy: "no-referrer" }
            }
            ShowWords { words: post.words.clone() }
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

#[component]
fn ShowYesActions(
    post: Post,
    on_change: EventHandler<Post>,
    on_ask: EventHandler<()>,
    on_given: EventHandler<Post>,
) -> Element {
    let attempt = use_attempt();
    let price = use_price_turn(&post, on_change);
    let given = post.clone();
    let save = move |_| {
        let post = given.clone();
        attempt.start(async move {
            on_given.call(save_yes(&post).await?);
            Ok(())
        });
    };
    let is_busy = attempt.is_running();
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            ShowMainPart {
                div { class: "grid grid-cols-2 gap-3",
                    button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_ask.call(()), "Ask for a change" }
                    if post.has_open_claim() {
                        Link { to: find_problem_page(&post), class: MAIN, "Check the words" }
                    } else if post.is_price_old {
                        ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
                    } else {
                        button { r#type: "button", class: MAIN, disabled: is_busy, onclick: save, "Say yes" }
                    }
                }
            }
            if attempt.has_problem() {
                Link { to: Route::PostPage { id: post.id.clone() }, class: SECOND, "Open the post" }
            }
        }
    }
}
