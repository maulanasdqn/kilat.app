use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;

#[component]
pub fn ShowCodeBlock(title: &'static str, text: String) -> Element {
    let toasts = use_toasts();
    let copied = text.clone();
    rsx! {
        div { class: "relative",
            button {
                class: "absolute right-2 top-2 inline-flex items-center gap-1.5 rounded-md bg-card px-2 py-1 text-xs text-muted-foreground transition-all hover:text-foreground active:scale-95",
                onclick: move |_| {
                    copy_to_clipboard(&copied);
                    toasts.show(IconName::Copy, "Copied to the clipboard.");
                },
                ShowIcon { name: IconName::Copy, class: "size-3.5" }
                "Copy {title}"
            }
            pre { class: "max-h-[32rem] overflow-auto rounded-md border border-border bg-background/80 p-4 pt-10 font-mono text-xs leading-relaxed", "{text}" }
        }
    }
}
