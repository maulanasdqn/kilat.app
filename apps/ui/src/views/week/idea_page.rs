use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::idea_calls::hide_idea;
use crate::api::idea_calls::load_ideas;
use crate::api::idea_calls::restore_idea;
use crate::api::idea_calls::start_batch;
use crate::api::idea_types::BatchIdea;
use crate::api::idea_types::IdeaPage;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::ShowCreateEnd;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::week::chosen::count_shown;
use crate::views::week::chosen::has_free_row;
use crate::views::week::chosen::ChosenIdea;
use crate::views::week::idea_row::ShowIdeaRow;
use crate::views::week::idea_sheet::ShowIdeaSheet;
use crate::views::week::idea_words::format_page_detail;
use crate::views::week::idea_words::format_write_label;
use crate::views::week::wait_card::ShowIdeaSplit;
use crate::views::week::wait_card::ShowWaitPart;

const CONFLICT: u16 = 409;
const LINE: &str = "text-base leading-6 text-muted-foreground";
type Ideas = Signal<Vec<ChosenIdea>>;

#[component]
pub fn ShowWeekIdeas() -> Element {
    let found = use_api(load_ideas);
    let page = found.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-5",
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            match page {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) if page.is_plan_over() => rsx! {
                    h1 { class: TITLE, "Ideas for your week" }
                    ShowCreateEnd {}
                },
                Some(Ok(page)) => rsx! { ShowIdeaList { page } },
            }
        }
    }
}

fn start_restore((mut ideas, place): (Ideas, usize), idea: ChosenIdea, toasts: Toasts) {
    spawn_forever(async move {
        if !idea.is_own() {
            if let Err(error) = restore_idea(&idea.key).await {
                return toasts.show(IconName::CircleAlert, error.to_string());
            }
        }
        if let Ok(mut ideas) = ideas.try_write() {
            let place = place.min(ideas.len());
            ideas.insert(place, idea);
        }
    });
}

fn start_remove(mut ideas: Ideas, idea: ChosenIdea, toasts: Toasts) {
    spawn_forever(async move {
        if !idea.is_own() {
            if let Err(error) = hide_idea(&idea.key).await {
                return toasts.show(IconName::CircleAlert, error.to_string());
            }
        }
        let place = ideas.peek().iter().position(|row| row.key == idea.key);
        ideas.write().retain(|row| row.key != idea.key);
        let place = place.unwrap_or_default();
        let undo = move || start_restore((ideas, place), idea.clone(), toasts);
        toasts.show_action("Idea removed", ToastAction::build("Undo", undo));
    });
}

fn save_idea(mut ideas: Ideas, idea: ChosenIdea) {
    let mut rows = ideas.write();
    match rows.iter_mut().find(|row| row.key == idea.key) {
        Some(row) => *row = idea,
        None => rows.push(idea),
    }
}

#[component]
fn ShowIdeaList(page: IdeaPage) -> Element {
    let ideas = use_signal(|| page.ideas.iter().cloned().map(ChosenIdea::from).collect());
    let ideas: Ideas = ideas;
    let mut opened = use_signal(|| None::<ChosenIdea>);
    let mut number = use_signal(|| 0_usize);
    let total = ideas.read().len();
    let count = count_shown(total, page.posts_left);
    let mut shown = ideas();
    let rest = shown.split_off(count);
    let has_more = has_free_row(total, page.posts_left);
    let detail = format_page_detail((total, page.ideas.len()), &page);
    let on_open = move |idea| opened.set(Some(idea));
    let add_own = move |_| {
        number += 1;
        opened.set(Some(ChosenIdea::build_own(number())));
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "Ideas for your week" }
            p { class: LINE, "{detail}" }
        }
        ShowIdeaParts { page: page.clone(), ideas, shown: shown.clone(), rest, on_open }
        if has_more {
            button { r#type: "button", class: "inline-flex min-h-11 w-fit cursor-pointer items-center text-base font-semibold text-foreground underline", onclick: add_own, "Add my own idea" }
        }
        if count > 0 {
            div { class: "flex-1" }
            ShowWriteBar { ideas: shown.iter().map(ChosenIdea::build_request).collect::<Vec<_>>(), post_credits: page.post_credits }
        }
        for idea in opened() {
            ShowIdeaSheet { key: "{idea.key}", idea, has_products: page.has_products,
                on_save: move |idea| { save_idea(ideas, idea); opened.set(None); },
                on_close: move |()| opened.set(None),
            }
        }
    }
}

#[component]
fn ShowIdeaParts(
    page: IdeaPage,
    ideas: Ideas,
    shown: Vec<ChosenIdea>,
    rest: Vec<ChosenIdea>,
    on_open: EventHandler<ChosenIdea>,
) -> Element {
    let total = shown.len() + rest.len();
    let is_split = !shown.is_empty() && total > page.posts_left;
    rsx! {
        if page.is_stopped() {
            section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4", aria_label: "Your credits",
                ShowWaitPart { page: page.clone(), count: total, has_link: false }
            }
        }
        if !shown.is_empty() {
            ShowIdeaRows { shown, ideas, on_open }
        }
        if is_split {
            ShowIdeaSplit { page, count: total }
        }
        if !rest.is_empty() {
            ShowIdeaRows { shown: rest, ideas, on_open }
        }
    }
}

#[component]
fn ShowIdeaRows(
    shown: Vec<ChosenIdea>,
    ideas: Ideas,
    on_open: EventHandler<ChosenIdea>,
) -> Element {
    let toasts = use_toasts();
    rsx! {
        ul { class: "flex flex-col divide-y divide-border border-y border-border",
            for idea in shown {
                ShowIdeaRow { key: "{idea.key}", idea: idea.clone(),
                    on_open: { let idea = idea.clone(); move |()| on_open.call(idea.clone()) },
                    on_remove: move |()| start_remove(ideas, idea.clone(), toasts),
                }
            }
        }
    }
}

#[component]
fn ShowWriteBar(ideas: Vec<BatchIdea>, post_credits: Option<i64>) -> Element {
    let attempt = use_attempt();
    let pages = navigator();
    let label = format_write_label(ideas.len(), post_credits);
    let start = move |_| {
        let ideas = ideas.clone();
        attempt.start(async move {
            match start_batch(&ideas).await {
                Ok(()) | Err(ApiError::Status(CONFLICT, _)) => {}
                Err(error) => return Err(Problem::from(error)),
            }
            pages.push(Route::WeekWriting {});
            Ok(())
        });
    };
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "{label}" }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "You read each one before it goes out" }
        }
    }
}
