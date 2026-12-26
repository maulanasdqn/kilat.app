use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::questions::look_row::LookRow;

pub const LOOK_TITLE: &str = "look-title";

#[component]
pub fn ShowLookCard(rows: Vec<LookRow>) -> Element {
    rsx! {
        section { role: "status", class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { id: LOOK_TITLE, tabindex: "-1", class: "text-lg font-bold leading-7 text-foreground outline-none", "We read what buyers ask" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "This takes a few minutes. You can leave this page" }
            }
            ul { class: "flex flex-col gap-3",
                for row in rows {
                    ShowLookRow { key: "{row.word}", row }
                }
            }
        }
    }
}

#[component]
fn ShowLookRow(row: LookRow) -> Element {
    let line = row.format_line();
    let (name, class) = if row.is_running {
        (
            IconName::Loader,
            "size-5 shrink-0 animate-spin text-primary",
        )
    } else {
        (IconName::Check, "size-5 shrink-0 text-foreground")
    };
    rsx! {
        li { class: "flex items-start gap-3 text-base leading-6 text-foreground",
            span { class: "flex h-6 items-center", ShowIcon { name, class } }
            span { class: "min-w-0 [overflow-wrap:anywhere]", "{line}" }
        }
    }
}
