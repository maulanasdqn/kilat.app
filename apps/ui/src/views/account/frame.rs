use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::door_panel::ShowDoorPanel;

pub const TEXT_LINK: &str =
    "block min-h-11 w-full cursor-pointer py-2.5 text-center text-base font-semibold \
    text-foreground hover:underline";

const MAIN_LOOK: &str = "bg-primary text-primary-foreground hover:bg-primary/85";
const QUIET_LOOK: &str = "border border-border text-foreground hover:bg-muted";

#[component]
pub fn ShowAccountFrame(
    title: String,
    #[props(default)] detail: String,
    #[props(default)] on_back: Option<EventHandler<()>>,
    #[props(default)] has_panel: bool,
    children: Element,
    actions: Element,
) -> Element {
    let page_title = format!("{title} | kilat");
    let column = rsx! {
        document::Title { "{page_title}" }
        ShowFrameColumn { title, detail, on_back, actions, {children} }
    };
    if !has_panel {
        return rsx! {
            main { class: "motion-page mx-auto flex min-h-dvh w-full max-w-md flex-col px-5 py-8 sm:justify-center", {column} }
        };
    }
    rsx! {
        div { class: "grid min-h-dvh lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]",
            main { class: "motion-page mx-auto flex w-full max-w-sm flex-col px-5 py-8 sm:justify-center lg:py-12", {column} }
            ShowDoorPanel {}
        }
    }
}

#[component]
fn ShowFrameColumn(
    title: String,
    detail: String,
    on_back: Option<EventHandler<()>>,
    children: Element,
    actions: Element,
) -> Element {
    rsx! {
        if let Some(on_back) = on_back {
            button { r#type: "button", class: "-my-2.5 h-11 cursor-pointer self-start text-base font-semibold text-foreground hover:underline", onclick: move |_| on_back.call(()), "Back" }
        } else {
            div { class: "flex items-center gap-2.5 text-lg font-semibold text-foreground",
                ShowIcon { name: IconName::Zap, class: "size-5 fill-current text-brand" }
                "kilat"
            }
        }
        h1 { class: "mt-8 text-3xl font-bold tracking-tight text-foreground", "{title}" }
        if !detail.is_empty() {
            p { class: "mt-3 text-base leading-relaxed text-muted-foreground", "{detail}" }
        }
        div { class: "mt-8 flex flex-1 flex-col gap-5 sm:flex-none", {children} }
        div { class: "mt-8 flex flex-col gap-2", {actions} }
    }
}

#[component]
pub fn ShowSubmitButton(
    label: String,
    is_running: bool,
    #[props(default)] is_quiet: bool,
    #[props(default)] is_stopped: bool,
) -> Element {
    let look = if is_quiet { QUIET_LOOK } else { MAIN_LOOK };
    rsx! {
        button {
            r#type: "submit",
            disabled: is_running || is_stopped,
            class: "motion-press flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-lg text-base font-semibold {look} focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60",
            if is_running {
                ShowIcon { name: IconName::Loader, class: "animate-spin" }
            }
            "{label}"
        }
    }
}
