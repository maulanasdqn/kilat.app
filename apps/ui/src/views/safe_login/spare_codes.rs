use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::browser::save_text_file;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const FILE: &str = "kilat-backup-codes.txt";
const QUIET: &str = "flex h-12 w-full cursor-pointer items-center justify-center rounded-lg \
    border border-foreground/40 px-3 text-base font-semibold text-foreground hover:bg-muted";

#[component]
pub fn ShowSpareCodes(codes: Vec<String>, on_done: EventHandler<()>) -> Element {
    let toasts = use_toasts();
    let text = codes.join("\n");
    let file = format!("kilat backup codes. Each one works one time\n\n{text}\n");
    let copy = move |_| {
        copy_to_clipboard(&text);
        toasts.show(IconName::Copy, "You copied the 8 codes");
    };
    rsx! {
        div { class: "flex flex-col gap-6 pb-6",
            div { class: "flex flex-col gap-2",
                h1 { tabindex: "-1", class: "{TITLE} outline-none", "Save your 8 backup codes" }
                p { class: "text-base leading-6 text-foreground/80", "The second step is on. If you lose your phone, a backup code lets you in. Each one works one time" }
            }
            ul { class: "grid grid-cols-2 gap-x-6 gap-y-3 rounded-lg bg-muted p-5 text-lg font-semibold tracking-wide text-foreground",
                for code in codes {
                    li { key: "{code}", "{code}" }
                }
            }
            div { class: "grid grid-cols-2 gap-3",
                button { r#type: "button", class: QUIET, onclick: copy, "Copy all" }
                button { r#type: "button", class: QUIET, onclick: move |_| save_text_file(FILE, &file), "Save as a file" }
            }
            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "Do not keep them only on this phone. kilat shows them one time" }
        }
        ShowActionBar {
            ShowMainPart {
                button { r#type: "button", class: MAIN, onclick: move |_| on_done.call(()), "I saved my codes" }
            }
        }
    }
}
