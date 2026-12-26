use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const BLOCKED_TITLE: &str = "This phone blocks messages from kilat";
pub const BLOCKED_TEXT: &str = "Open the settings of your phone, and then Notifications. \
    Find kilat, or the browser that you use, and permit its messages. Then open this page again";

#[component]
pub fn ShowMessageSample(
    title: String,
    text: String,
    #[props(default = "bg-foreground/10")] class: &'static str,
) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 rounded-lg p-3 {class}",
            div { class: "flex size-10 shrink-0 items-center justify-center rounded-lg bg-black text-bolt",
                ShowIcon { name: IconName::Zap, class: "size-5 fill-current" }
            }
            div { class: "min-w-0 flex-1",
                p { class: "text-[0.9375rem] font-semibold leading-[1.375rem] text-foreground", "{title}" }
                p { class: "truncate text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{text}" }
            }
        }
    }
}

#[component]
pub fn ShowBlockedNote() -> Element {
    rsx! {
        div { role: "status", class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "text-base font-semibold text-foreground", "{BLOCKED_TITLE}" }
            p { class: "text-base leading-6 text-foreground/80", "{BLOCKED_TEXT}" }
        }
    }
}
