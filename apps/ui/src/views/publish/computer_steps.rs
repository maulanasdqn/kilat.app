use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::publish::computer_open::copy_words;
use crate::views::publish::computer_open::save_named_files;
use crate::views::publish::computer_open::NamedFile;
use crate::views::publish::computer_open::OpenedSite;
use crate::views::publish::computer_turn::SiteTurn;
use crate::views::publish::computer_words::find_site;
use crate::views::publish::computer_words::format_file_kind;
use crate::views::publish::computer_words::format_file_place;
use crate::views::publish::computer_words::format_first_step;
use crate::views::publish::post_loader::use_posted_turn;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::time_sheet::format_time_action;
use crate::views::publish::time_sheet::ShowTimeSheet;

const ACTION: &str = "min-h-11 w-fit cursor-pointer text-base font-semibold text-foreground \
    underline underline-offset-4";
const BLOCKED_COPY: &str =
    "Your browser did not copy them. Mark the words on this page, and copy them";

#[component]
pub fn ShowComputerSteps(
    post: Post,
    place: PostPlace,
    files: Vec<NamedFile>,
    opened: OpenedSite,
    turn: SiteTurn,
    on_change: EventHandler<Post>,
) -> Element {
    let name = place.get_name();
    let text = post.build_place_text(place);
    let last = if files.is_empty() { 2 } else { 3 };
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowPostTitle { title: "Now finish it on {name}" }
            if opened.is_open {
                p { class: "text-base leading-6 text-muted-foreground", "{name} is open in the next tab" }
            } else {
                div { role: "status", class: "mt-2 flex flex-col gap-3 rounded-lg bg-warning/15 p-4",
                    p { class: "text-base font-semibold leading-6 text-foreground", "Your browser stopped the new tab" }
                    a { class: SECOND, href: find_site(place), target: "_blank", rel: "noopener noreferrer", "Open {name} here" }
                }
            }
        }
        ol { class: "flex flex-col border-t border-border",
            ShowStep { count: 1, title: format_first_step(place) }
            if !files.is_empty() {
                ShowFileStep { files }
            }
            ShowWordStep { count: last, text, has_copy: opened.is_copied }
        }
        ShowEndActions { post, place, turn, on_change }
    }
}

#[component]
fn ShowStep(
    count: usize,
    title: String,
    #[props(default)] detail: String,
    children: Element,
) -> Element {
    rsx! {
        li { class: "flex items-center gap-4 border-b border-border py-3",
            span { aria_hidden: "true", class: "w-5 shrink-0 text-xl font-bold leading-7 text-brand", "{count}" }
            div { class: "flex min-w-0 flex-1 flex-wrap items-center justify-between gap-x-6",
                div { class: "min-w-0",
                    p { class: "text-base leading-6 text-foreground", "{title}" }
                    if !detail.is_empty() {
                        p { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
                    }
                }
                {children}
            }
        }
    }
}

#[component]
fn ShowFileStep(files: Vec<NamedFile>) -> Element {
    let title = format!("Choose {}", format_file_kind(&files));
    let detail = format_file_place(&files);
    let label = if files.len() > 1 {
        "Save them again"
    } else {
        "Save it again"
    };
    rsx! {
        ShowStep { count: 2, title, detail,
            button { r#type: "button", class: ACTION, onclick: move |_| save_named_files(&files), "{label}" }
        }
    }
}

#[component]
fn ShowWordStep(count: usize, text: String, has_copy: bool) -> Element {
    let mut is_copied = use_signal(|| has_copy);
    use_effect(use_reactive!(|has_copy| is_copied.set(has_copy)));
    let mut has_tried = use_signal(|| false);
    let copy = move |_| {
        let text = text.clone();
        spawn(async move {
            is_copied.set(copy_words(&text).await);
            has_tried.set(true);
        });
    };
    let (title, detail, label) = match (is_copied(), has_tried()) {
        (true, _) => ("Paste your words", "They are copied", "Copy them again"),
        (_, false) => ("Copy your words, and paste them", "", "Copy your words"),
        _ => ("Copy your words, and paste them", BLOCKED_COPY, "Try again"),
    };
    rsx! {
        ShowStep { count, title, detail,
            button { r#type: "button", class: ACTION, onclick: copy, "{label}" }
        }
    }
}

#[component]
fn ShowEndActions(
    post: Post,
    place: PostPlace,
    turn: SiteTurn,
    on_change: EventHandler<Post>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let attempt = use_attempt();
    let save = use_posted_turn((&post.id, place), attempt, on_change);
    let name = place.get_name();
    let later = format_time_action(&post);
    rsx! {
        div { class: "flex flex-col gap-3",
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: move |_| save.call(()), "I posted it" }
            div { class: "flex flex-wrap justify-center gap-x-8",
                button { r#type: "button", class: "{TEXT_LINK} w-auto!", onclick: move |_| turn.open.call(()), "Open {name} again" }
                button { r#type: "button", class: "{TEXT_LINK} w-auto!", onclick: move |_| is_open.set(true), "{later}" }
            }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
