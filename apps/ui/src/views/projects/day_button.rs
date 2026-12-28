use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::views::projects::day_words::find_day_words;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;

const BUTTON: &str = "relative z-10 shrink-0 cursor-pointer whitespace-nowrap rounded text-left \
    hover:underline";

#[component]
pub fn ShowCardDay(
    card: ProjectCard,
    #[props(default = "min-h-6")] class: &'static str,
) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let Some(words) = find_day_words(&project, &card) else {
        return rsx! {};
    };
    let name = get_plan_words(project.template).name;
    let label = format!("{name} of {}: {}", card.title, words.format_full());
    rsx! {
        button { r#type: "button", class: "{BUTTON} {class} {words.turn.get_look()}", aria_label: label, aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Day(card.id.clone())), "{words.text}" }
    }
}

#[component]
pub fn ShowPickDay(card: ProjectCard, class: &'static str) -> Element {
    let desk = use_desk();
    rsx! {
        button { r#type: "button", class: "{BUTTON} underline {class}", aria_label: "Pick a day for {card.title}", aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Day(card.id.clone())), "Pick a day" }
    }
}
