use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const TABLE_FRAME: &str = "hidden xl:block";
pub const TABLE: &str = "w-full table-fixed border-collapse";
pub const TABLE_HEAD: &str = "border-b border-foreground/20";
pub const TABLE_BODY: &str = "motion-stagger divide-y divide-border";
pub const TABLE_ROW: &str = "group relative";
pub const HEAD: &str =
    "pb-3 pr-6 text-left text-[0.9375rem] font-medium text-muted-foreground last:pr-0";
pub const CELL: &str = "py-4 pr-6 align-middle last:pr-0";
pub const SMALL: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
pub const STRONG: &str = "text-[1.0625rem] font-semibold leading-6 tabular-nums text-foreground";
pub const ROW_LINK: &str = "line-clamp-2 break-words text-[1.0625rem] font-semibold leading-6 text-foreground outline-none after:absolute after:inset-0 group-hover:underline";
pub const CHIP_ROW: &str =
    "-mx-4 flex gap-1.5 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:flex-wrap sm:px-0";

#[component]
pub fn ShowHeadCell(label: &'static str, width: &'static str) -> Element {
    rsx! {
        th { class: "{HEAD} {width}", scope: "col", "{label}" }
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
            class: "inline-flex h-11 shrink-0 xl:h-8 cursor-pointer items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors {look}",
            onclick: move |_| on_pick.call(()),
            ShowIcon { name: icon, class: "size-3.5 text-brand" }
            "{label}"
        }
    }
}
