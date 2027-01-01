use dioxus::prelude::*;

use crate::layout::theme_button::ShowThemeButton;
use crate::parts::use_home_part;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::door_panel::ShowDoorPanel;

pub const TEXT_LINK: &str =
    "block min-h-11 w-full cursor-pointer py-2.5 text-center text-base font-semibold \
    text-foreground hover:underline";
pub const DOOR_LINK: &str =
    "mx-auto block cursor-pointer py-1 text-center text-sm text-foreground underline \
    decoration-foreground/40 underline-offset-4 hover:decoration-foreground";

const MAIN_LOOK: &str = "bg-primary text-primary-foreground hover:bg-primary/85";
const QUIET_LOOK: &str = "border border-border text-foreground hover:bg-muted";
const BOX_SHAPE: &str = "h-12 rounded-lg text-base font-semibold";
const COMPACT_SHAPE: &str = "h-11 rounded-lg text-sm font-medium";

#[component]
pub fn ShowAccountFrame(
    title: String,
    #[props(default)] detail: String,
    #[props(default)] on_back: Option<EventHandler<()>>,
    #[props(default)] has_panel: bool,
    #[props(default)] has_bar: bool,
    #[props(default = true)] has_logo: bool,
    children: Element,
    actions: Element,
) -> Element {
    let page_title = format!("{title} | kilat");
    use_home_part(has_panel);
    if !has_panel {
        return rsx! {
            document::Title { "{page_title}" }
            main { class: "motion-page mx-auto flex min-h-dvh w-full max-w-md flex-col px-4 py-8 sm:justify-center",
                if on_back.is_none() && has_logo { ShowLogo {} }
                ShowFrameColumn { title, detail, on_back, has_bar, is_first: !has_logo, actions, {children} }
            }
        };
    }
    rsx! {
        document::Title { "{page_title}" }
        div { class: "grid min-h-dvh bg-background lg:h-dvh lg:grid-cols-2 lg:p-3",
            div { class: "flex min-h-dvh flex-col px-6 pt-5 pb-8 lg:min-h-0 lg:overflow-y-auto lg:px-6 lg:pt-2",
                header { class: "flex items-center justify-between",
                    ShowLogo {}
                    ShowThemeButton {}
                }
                main { class: "motion-page mx-auto flex w-full max-w-[27rem] flex-1 flex-col justify-center py-10",
                    ShowFrameColumn { title, detail, on_back, is_compact: true, actions, {children} }
                }
            }
            ShowDoorPanel {}
        }
    }
}

#[component]
fn ShowLogo() -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5 text-xl font-semibold tracking-tight text-foreground",
            span { class: "flex size-8 items-center justify-center rounded-lg bg-bolt text-black",
                ShowIcon { name: IconName::Zap, class: "size-4 fill-current" }
            }
            "kilat"
        }
    }
}

#[component]
fn ShowFrameColumn(
    title: String,
    detail: String,
    on_back: Option<EventHandler<()>>,
    #[props(default)] is_compact: bool,
    #[props(default)] has_bar: bool,
    #[props(default)] is_first: bool,
    children: Element,
    actions: Element,
) -> Element {
    let title_look = match (is_compact, is_first) {
        (true, _) => "text-2xl font-semibold",
        (false, true) => "text-3xl font-bold",
        (false, false) => "mt-8 text-3xl font-bold",
    };
    let detail_look = if is_compact {
        "mt-1.5 text-sm"
    } else {
        "mt-3 text-base"
    };
    let gap = if is_compact {
        "mt-7 gap-4"
    } else {
        "mt-8 gap-5"
    };
    rsx! {
        if let Some(on_back) = on_back {
            button { r#type: "button", class: "-my-2.5 mb-4 h-11 cursor-pointer self-start text-sm font-semibold text-foreground hover:underline", onclick: move |_| on_back.call(()), "Back" }
        }
        h1 { class: "{title_look} tracking-tight text-foreground", "{title}" }
        if !detail.is_empty() {
            p { class: "{detail_look} leading-relaxed text-muted-foreground", "{detail}" }
        }
        div { class: "{gap} flex flex-1 flex-col sm:flex-none", {children} }
        if has_bar {
            ShowActionBar { class: "mt-6 gap-3", {actions} }
        } else {
            div { class: "mt-6 flex flex-col gap-3", {actions} }
        }
    }
}

#[component]
pub fn ShowSubmitButton(
    label: String,
    is_running: bool,
    #[props(default)] is_quiet: bool,
    #[props(default)] is_stopped: bool,
    #[props(default)] is_compact: bool,
) -> Element {
    let look = if is_quiet { QUIET_LOOK } else { MAIN_LOOK };
    let shape = if is_compact { COMPACT_SHAPE } else { BOX_SHAPE };
    rsx! {
        button {
            r#type: "submit",
            disabled: is_running || is_stopped,
            class: "motion-press flex w-full cursor-pointer items-center justify-center gap-2 {shape} {look} focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60",
            if is_running {
                ShowIcon { name: IconName::Loader, class: "animate-spin" }
            }
            "{label}"
        }
    }
}
