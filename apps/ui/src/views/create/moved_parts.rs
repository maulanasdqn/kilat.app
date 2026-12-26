use dioxus::prelude::*;

use crate::api::moved_types::WorkPart;
use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::browser::copy_to_clipboard;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::text_language::find_text_language;

const COPIED: &str = "The words are copied";
const ACTION: &str = "inline-flex min-h-11 cursor-pointer items-center self-start \
    text-[0.9375rem] font-semibold text-foreground hover:underline";
const HEAD: &str = "text-base font-semibold leading-6 text-foreground";

#[component]
pub fn ShowCopyButton(text: String, label: &'static str, class: &'static str) -> Element {
    let toasts = use_toasts();
    let start = move |_| {
        copy_to_clipboard(&text);
        toasts.show(IconName::CircleCheck, COPIED);
    };
    rsx! {
        button { r#type: "button", class, onclick: start, "{label}" }
    }
}

#[component]
fn ShowPart(part: WorkPart, name: String) -> Element {
    let text = part.build_text();
    let lang = find_text_language(&text);
    rsx! {
        li { class: "flex flex-col gap-1 rounded-lg bg-muted p-5",
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{name}" }
            if !part.title.is_empty() {
                p { class: "break-words text-lg font-bold leading-7 text-foreground", lang, "{part.title}" }
            }
            if !part.text.is_empty() {
                p { class: "whitespace-pre-line break-words text-base leading-[1.625rem] text-foreground", lang, "{part.text}" }
            }
            ShowCopyButton { text, label: "Copy this part", class: ACTION }
        }
    }
}

#[component]
pub fn ShowMovedWords(post: Post) -> Element {
    let is_thread = post.is_thread();
    let text = post.words.build_text();
    let lang = find_text_language(&text);
    let title = post.moved.as_ref().map(|work| work.kind.get_part_title());
    let parts = post.moved.map(|work| work.parts).unwrap_or_default();
    let count = parts.len();
    rsx! {
        if !is_thread {
            p { class: "whitespace-pre-line break-words rounded-lg bg-muted p-5 text-base leading-[1.625rem] text-foreground", lang, "{text}" }
        }
        if count > 0 {
            section { class: "flex flex-col gap-3",
                if let Some(title) = title.filter(|_| !is_thread) {
                    h2 { class: HEAD, "{title}" }
                }
                ol { class: "flex flex-col gap-3",
                    for (place , part) in parts.into_iter().enumerate() {
                        ShowPart { key: "{place}", part, name: "{place + 1} of {count}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ShowMovedFiles(post: Post) -> Element {
    let way = use_post_way();
    let files = post.list_work_files();
    if files.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: HEAD, if way.is_link() { "The files" } else { "Your files" } }
            ul { class: "grid grid-cols-2 gap-4 sm:grid-cols-3",
                for (place , file) in files.iter().enumerate() {
                    li { key: "{place}", class: "flex flex-col gap-1",
                        if file.is_clip() {
                            video { class: "aspect-square w-full rounded-lg bg-black object-contain", src: way.build_work_path(&post.id, place), aria_label: "Video {place + 1}", controls: true, preload: "metadata", "playsinline": "true" }
                        } else {
                            img { class: "aspect-square w-full rounded-lg bg-muted object-contain", src: way.build_work_path(&post.id, place), alt: "Picture {place + 1}", loading: "lazy" }
                        }
                        if !way.is_link() {
                            a { href: "{way.build_work_path(&post.id, place)}?is_download=true", class: ACTION, download: "", aria_label: "Download file {place + 1}", "Download" }
                        }
                    }
                }
            }
        }
    }
}
