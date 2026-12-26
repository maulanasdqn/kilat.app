use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const TABLE_FRAME: &str =
    "hidden overflow-hidden rounded-xl border border-border bg-card xl:block";
pub const TABLE: &str = "w-full table-fixed border-collapse";
pub const TABLE_HEAD: &str = "border-b border-border bg-muted/40";
pub const TABLE_BODY: &str = "motion-stagger divide-y divide-border";
pub const TABLE_ROW: &str = "group relative transition-colors hover:bg-muted/40";
pub const HEAD: &str = "px-4 py-3 text-left text-sm font-medium text-muted-foreground";
pub const CELL: &str = "px-4 py-4 align-top";
pub const SMALL: &str = "text-sm leading-5 text-muted-foreground";
pub const STRONG: &str = "text-base font-semibold tabular-nums text-foreground";
pub const ROW_LINK: &str = "line-clamp-2 break-words text-sm font-semibold text-foreground outline-none after:absolute after:inset-0 group-hover:underline";
pub const CHIP_ROW: &str =
    "-mx-4 flex gap-1.5 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:flex-wrap sm:px-0";

#[component]
pub fn ShowHeadCell(icon: IconName, label: &'static str, width: &'static str) -> Element {
    rsx! {
        th { class: "{HEAD} {width}",
            span { class: "inline-flex items-center gap-1.5",
                ShowIcon { name: icon, class: "size-3.5" }
                "{label}"
            }
        }
    }
}

#[component]
pub fn ShowPresetChip(
    label: &'static str,
    icon: IconName,
    is_active: bool,
    on_pick: EventHandler<()>,
) -> Element {
    let look = if is_active {
        "border-foreground/30 bg-muted text-foreground"
    } else {
        "border-transparent text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    rsx! {
        button {
            r#type: "button",
            aria_pressed: is_active,
            class: "inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors {look}",
            onclick: move |_| on_pick.call(()),
            ShowIcon { name: icon, class: "size-3.5 text-brand" }
            "{label}"
        }
    }
}
