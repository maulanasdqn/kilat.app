use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::browser::scroll_to_element;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::switch::ShowSwitch;
use crate::ui::toast::use_toasts;
use crate::views::format::format_bytes;

const MAX_MARKS: usize = 2000;
const ACTIVE_MARK_ID: &str = "html-match-active";
const TOOL_BUTTON: &str = "grid size-8 place-items-center rounded-md border border-border text-muted-foreground transition-all hover:bg-muted hover:text-foreground active:scale-95";

#[derive(Clone, Debug, PartialEq)]
pub enum HtmlPiece {
    Plain(String),
    Match(usize, String),
}

pub fn find_match_starts(html: &str, needle: &str) -> Vec<usize> {
    if needle.is_empty() {
        return Vec::new();
    }
    let haystack = html.to_ascii_lowercase();
    let lowered = needle.to_ascii_lowercase();
    haystack
        .match_indices(&lowered)
        .map(|(start, _)| start)
        .collect()
}

pub fn build_pieces(html: &str, needle_length: usize, starts: &[usize]) -> Vec<HtmlPiece> {
    let mut pieces = Vec::new();
    let mut cursor = 0;
    for (position, start) in starts.iter().take(MAX_MARKS).enumerate() {
        let end = start + needle_length;
        pieces.push(HtmlPiece::Plain(html[cursor..*start].to_string()));
        pieces.push(HtmlPiece::Match(position, html[*start..end].to_string()));
        cursor = end;
    }
    pieces.push(HtmlPiece::Plain(html[cursor..].to_string()));
    pieces
}

pub fn get_step_target(active: usize, total: usize, is_forward: bool) -> usize {
    match (total, is_forward) {
        (0, _) => 0,
        (_, true) => (active + 1) % total,
        (_, false) => (active + total - 1) % total,
    }
}

#[component]
pub fn ShowHtmlViewer(html: String) -> Element {
    let search = use_signal(String::new);
    let mut active = use_signal(|| 0_usize);
    let is_wrapped = use_signal(|| true);
    let needle = search();
    let starts = find_match_starts(&html, &needle);
    let shown = starts.len().min(MAX_MARKS);
    use_effect(move || {
        let _ = (active(), search());
        scroll_to_element(ACTIVE_MARK_ID);
    });
    let step = move |is_forward: bool| active.set(get_step_target(active(), shown, is_forward));
    let wrap = if is_wrapped() {
        "whitespace-pre-wrap break-all"
    } else {
        "whitespace-pre"
    };
    rsx! {
        div { class: "space-y-3",
            ShowHtmlToolbar { html: html.clone(), search, active, is_wrapped, total: starts.len(), on_step: step }
            if starts.len() > MAX_MARKS {
                p { class: "text-xs text-muted-foreground", "The page has {starts.len()} matches. The viewer marks the first {MAX_MARKS}." }
            }
            pre { class: "max-h-[36rem] overflow-auto rounded-md border border-border bg-background/80 p-4 font-mono text-xs leading-relaxed {wrap}",
                for (position, piece) in build_pieces(&html, needle.len(), &starts).into_iter().enumerate() {
                    match piece {
                        HtmlPiece::Plain(text) => rsx! { span { key: "{position}", "{text}" } },
                        HtmlPiece::Match(index, text) => rsx! { ShowMatchMark { key: "{position}", text, is_active: index == active() } },
                    }
                }
            }
        }
    }
}

#[component]
fn ShowMatchMark(text: String, is_active: bool) -> Element {
    let state = if is_active {
        "bg-brand text-primary-foreground ring-2 ring-brand/40 motion-pop"
    } else {
        "bg-brand/25 text-foreground"
    };
    rsx! {
        mark { class: "rounded-sm {state}", id: if is_active { ACTIVE_MARK_ID } else { "" }, "{text}" }
    }
}

fn build_counter(active: usize, total: usize) -> String {
    if total == 0 {
        return "0 matches".to_string();
    }
    format!("{} of {total}", active + 1)
}

#[component]
fn ShowHtmlToolbar(
    html: String,
    search: Signal<String>,
    active: Signal<usize>,
    is_wrapped: Signal<bool>,
    total: usize,
    on_step: EventHandler<bool>,
) -> Element {
    let toasts = use_toasts();
    let shown = total.min(MAX_MARKS);
    let counter = build_counter(active(), total);
    let size = format_bytes(html.len() as i64);
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            label { class: "flex h-9 min-w-56 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm transition-colors focus-within:border-primary/50",
                ShowIcon { name: IconName::Search, class: "text-muted-foreground" }
                input {
                    class: "w-full bg-transparent outline-none placeholder:text-muted-foreground",
                    placeholder: "Search the raw HTML",
                    value: "{search}",
                    oninput: move |event| { search.set(event.value()); active.set(0); },
                    onkeydown: move |event| if event.key() == Key::Enter { on_step.call(!event.modifiers().shift()) },
                }
                span { class: "shrink-0 text-xs tabular-nums text-muted-foreground", "{counter}" }
            }
            button { class: TOOL_BUTTON, title: "Previous match", disabled: shown == 0, onclick: move |_| on_step.call(false), ShowIcon { name: IconName::ChevronLeft, class: "size-3.5" } }
            button { class: TOOL_BUTTON, title: "Next match", disabled: shown == 0, onclick: move |_| on_step.call(true), ShowIcon { name: IconName::ChevronRight, class: "size-3.5" } }
            label { class: "flex h-9 items-center gap-2 px-2 text-xs text-muted-foreground",
                ShowSwitch { is_on: is_wrapped(), on_toggle: move |is_on| is_wrapped.set(is_on) }
                "Wrap"
            }
            button { class: "inline-flex h-8 items-center gap-1.5 rounded-md border border-border px-2.5 text-xs text-muted-foreground transition-all hover:bg-muted hover:text-foreground active:scale-95",
                onclick: move |_| { copy_to_clipboard(&html); toasts.show(IconName::Copy, "Copied the HTML to the clipboard."); },
                ShowIcon { name: IconName::Copy, class: "size-3.5" }
                "Copy · {size}"
            }
        }
    }
}

#[cfg(test)]
#[path = "html_viewer_tests.rs"]
mod tests;
