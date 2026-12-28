use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::words::format_number;
use crate::views::waiting::move_focus_later;

pub const BACK: &str = "card-back";
pub const LINK: &str =
    "inline-flex min-h-11 cursor-pointer items-center text-[0.9375rem] font-semibold \
    text-foreground hover:underline";

#[component]
pub fn ShowPanelHead(card: ProjectCard) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let main = desk.board.read().find_main(&card).cloned();
    let name = main.as_ref().map_or(&project.name, |main| &main.title);
    let id = main.as_ref().map(|main| main.id.clone());
    let close = move |_| {
        let Some(id) = id.clone() else {
            desk.close();
            return;
        };
        desk.open(DeskSheet::Card(id));
        move_focus_later(BACK);
    };
    rsx! {
        div { class: "flex shrink-0 items-center justify-between gap-3 px-5 pt-3",
            button { id: BACK, r#type: "button", class: "{LINK} min-w-0 gap-2 text-base", onclick: close,
                ShowIcon { name: IconName::ArrowLeft }
                span { class: "truncate", "{name}" }
            }
            span { class: "shrink-0 text-[0.9375rem] text-muted-foreground", "{format_number(&project, &card)}" }
        }
    }
}

#[component]
pub fn ShowCardWords(card: ProjectCard, is_loaded: bool, on_open: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            div { class: "flex items-start gap-3",
                h2 { class: "min-w-0 flex-1 text-[1.75rem] font-bold leading-[2.125rem] tracking-tight text-foreground [overflow-wrap:anywhere]", "{card.title}" }
                button { r#type: "button", class: LINK, disabled: !is_loaded, aria_label: "Change the name and the text", onclick: move |_| on_open.call(()), "Change" }
            }
            if !card.text.is_empty() {
                p { class: "whitespace-pre-line text-base leading-6 text-foreground/85 [overflow-wrap:anywhere]", "{card.text}" }
            }
        }
    }
}
