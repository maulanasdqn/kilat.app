use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::early::use_page_api;
use crate::api::idea_calls::start_batch;
use crate::api::idea_calls::IDEAS_PATH;
use crate::api::idea_types::BatchIdea;
use crate::api::idea_types::IdeaPage;
use crate::api::public_settings::use_public_settings;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::writer_closed::ShowWriterClosed;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::ShowCreateEnd;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::week::card::READ_LINE;
use crate::views::week::card::READ_MILLIS;
use crate::views::week::chosen::ChosenIdea;
use crate::views::week::idea_moves::save_idea;
use crate::views::week::idea_moves::start_remove;
use crate::views::week::idea_moves::Ideas;
use crate::views::week::idea_row::ShowIdeaRow;
use crate::views::week::idea_sheet::ShowIdeaSheet;
use crate::views::week::idea_words::format_page_detail;
use crate::views::week::picture_part::ShowPictureIdeas;
use crate::views::week::price_words::format_idea_price;
use crate::views::week::price_words::format_write_label;
use crate::views::week::wait_card::ShowIdeaSplit;
use crate::views::week::wait_card::ShowWaitPart;

const CONFLICT: u16 = 409;
const LINE: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowWeekIdeas() -> Element {
    if !use_public_settings().is_writer_open {
        return rsx! { ShowWriterClosed { title: "Ideas for your week" } };
    }
    rsx! { ShowOpenIdeas {} }
}

#[component]
fn ShowOpenIdeas() -> Element {
    let mut found = use_page_api::<IdeaPage>(|| IDEAS_PATH.to_string());
    let page = found.read().clone();
    use_effect(move || {
        if matches!(&*found.read(), Some(Ok(page)) if page.is_waiting()) {
            spawn(async move {
                wait_for_millis(READ_MILLIS).await;
                found.restart();
            });
        }
    });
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
                Some(Ok(page)) if page.can_use_picture() => rsx! {
                    ShowPictureIdeas { page, on_done: move |()| found.restart() }
                },
                Some(Ok(page)) if page.is_waiting() => rsx! {
                    div { class: "flex flex-col gap-1",
                        h1 { class: TITLE, "Ideas for your week" }
                        p { class: LINE, role: "status", "{READ_LINE}" }
                    }
                    ShowLoadingRows {}
                },
                Some(Ok(page)) => rsx! { ShowIdeaList { page } },
            }
        }
    }
}

#[component]
fn ShowIdeaList(page: IdeaPage) -> Element {
    let ideas = use_signal(|| page.ideas.iter().cloned().map(ChosenIdea::from).collect());
    let ideas: Ideas = ideas;
    let mut opened = use_signal(|| None::<ChosenIdea>);
    let mut number = use_signal(|| 0_usize);
    let rows: Vec<bool> = ideas.read().iter().map(|idea| idea.has_cards).collect();
    let total = rows.len();
    let count = page.count_shown(&rows);
    let mut shown = ideas();
    let rest = shown.split_off(count);
    let has_more = page.has_free_row(&rows);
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
            ShowWriteBar { ideas: shown.iter().map(ChosenIdea::build_request).collect::<Vec<_>>(), label: format_write_label(&rows[..count], &page) }
        }
        for idea in opened() {
            ShowIdeaSheet { key: "{idea.key}", idea, has_products: page.brand.has_products,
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
    let rows = shown.iter().chain(&rest).map(|idea| idea.has_cards);
    let rows: Vec<bool> = rows.collect();
    let is_split = !shown.is_empty() && page.count_open(&rows) < total;
    let price = format_idea_price(&page);
    rsx! {
        if page.is_stopped() {
            section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4", aria_label: "Your credits",
                ShowWaitPart { page: page.clone(), count: total, has_link: false }
            }
        }
        if !shown.is_empty() {
            ShowIdeaRows { shown, price: price.clone(), ideas, on_open }
        }
        if is_split {
            ShowIdeaSplit { page, rows }
        }
        if !rest.is_empty() {
            ShowIdeaRows { shown: rest, price, ideas, on_open }
        }
    }
}

#[component]
fn ShowIdeaRows(
    shown: Vec<ChosenIdea>,
    price: Option<String>,
    ideas: Ideas,
    on_open: EventHandler<ChosenIdea>,
) -> Element {
    let toasts = use_toasts();
    rsx! {
        ul { class: "flex flex-col divide-y divide-border border-y border-border",
            for idea in shown {
                ShowIdeaRow { key: "{idea.key}", idea: idea.clone(), price: price.clone().filter(|_| idea.has_cards),
                    on_open: { let idea = idea.clone(); move |()| on_open.call(idea.clone()) },
                    on_remove: move |()| start_remove(ideas, idea.clone(), toasts),
                }
            }
        }
    }
}

#[component]
fn ShowWriteBar(ideas: Vec<BatchIdea>, label: String) -> Element {
    let attempt = use_attempt();
    let pages = navigator();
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
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "{label}" }
            }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "You read each one before it goes out" }
        }
    }
}
