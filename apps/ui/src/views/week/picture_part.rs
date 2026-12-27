use dioxus::prelude::*;

use crate::api::idea_types::IdeaPage;
use crate::browser::move_to_title;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::create::own_picture::use_picture_save;
use crate::views::create::own_picture::LOADS;
use crate::views::create::own_picture::PICTURE_FIELD;
use crate::views::create::own_picture::PICTURE_TYPES;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::week::card::LINE;
use crate::views::week::card::SECOND;
use crate::views::week::chosen::ChosenIdea;
use crate::views::week::idea_words::format_card_label;
use crate::views::week::idea_words::format_idea_reason;
use crate::views::week::picture_words::format_picture_title;
use crate::views::week::picture_words::START_LINE;

#[component]
pub fn ShowPictureButton(on_done: EventHandler<()>) -> Element {
    let (is_saving, problem, save) = use_picture_save(use_callback(move |_| on_done.call(())));
    let label = if is_saving() { LOADS } else { "Add a picture" };
    let look = if is_saving() { "opacity-60" } else { "" };
    rsx! {
        label { class: "relative {MAIN} {look} focus-within:ring-2 focus-within:ring-ring",
            span { aria_hidden: true, "{label}" }
            input { id: PICTURE_FIELD, class: "sr-only", r#type: "file", aria_label: label, accept: PICTURE_TYPES, disabled: is_saving(), onchange: save }
        }
        p { role: "alert", class: "text-[0.9375rem] leading-6 text-destructive empty:hidden", "{problem}" }
    }
}

#[component]
pub fn ShowPicturePart(count: usize) -> Element {
    let pages = navigator();
    let open_ideas = move |()| {
        pages.push(Route::WeekIdeas {});
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_picture_title(count)}" }
            p { class: LINE, "{START_LINE}" }
        }
        div { class: "flex flex-col gap-2",
            ShowPictureButton { on_done: open_ideas }
            Link { to: Route::WeekIdeas {}, class: SECOND, "{format_card_label(count)}" }
        }
    }
}

#[component]
fn ShowBareIdea(idea: ChosenIdea) -> Element {
    let detail = idea.reason.as_ref().map(format_idea_reason);
    let detail = detail.unwrap_or_default();
    rsx! {
        li { class: "flex flex-col gap-0.5 py-4",
            span { class: "break-words text-base font-semibold leading-6 text-foreground", "{idea.format_title()}" }
            span { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
        }
    }
}

#[component]
pub fn ShowPictureIdeas(page: IdeaPage, on_done: EventHandler<()>) -> Element {
    let count = page.ideas.len();
    let ideas = page.ideas.into_iter().map(ChosenIdea::from);
    let open_ideas = move |()| {
        on_done.call(());
        move_to_title();
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: "{TITLE} outline-none", tabindex: "-1", "{format_picture_title(count)}" }
            p { class: "text-base leading-6 text-muted-foreground", "{START_LINE}" }
        }
        ul { class: "flex flex-col divide-y divide-border border-y border-border",
            for idea in ideas {
                ShowBareIdea { key: "{idea.key}", idea }
            }
        }
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart {
                ShowPictureButton { on_done: open_ideas }
            }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "You can change it for each post" }
        }
    }
}
