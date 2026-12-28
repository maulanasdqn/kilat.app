use dioxus::prelude::*;

use crate::api::sales_calls::load_sales;
use crate::api::sales_calls::SalesDesk;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::views::projects::BoardFilter;

mod company_rows;
mod sales_page;
mod sales_words;

use sales_page::ShowSalesPage;

fn build_card_route((id, number): (String, i64)) -> Route {
    let filter = BoardFilter {
        card: Some(number),
        ..BoardFilter::default()
    };
    Route::Project { id, filter }
}

fn find_card(desk: &SalesDesk) -> Option<(String, i64)> {
    let mut projects = desk.projects.iter();
    projects.find_map(|project| Some((project.id.clone(), project.card_number?)))
}

fn save_number(desk: &SalesDesk, (id, number): &(String, i64)) -> SalesDesk {
    let mut desk = desk.clone();
    let mut projects = desk.projects.iter_mut();
    if let Some(project) = projects.find(|project| project.id == *id) {
        project.card_number = Some(*number);
    }
    desk
}

#[component]
pub fn ShowSalesButton(shop_id: String, class: &'static str) -> Element {
    let read = shop_id.clone();
    let mut answer = use_api(move || {
        let id = read.clone();
        async move { load_sales(&id).await }
    });
    let mut is_open = use_signal(|| false);
    let toasts = use_toasts();
    let pages = navigator();
    let desk = answer.read().clone().and_then(Result::ok);
    let Some(desk) = desk.filter(|desk| !desk.projects.is_empty()) else {
        return rsx! {};
    };
    let card = find_card(&desk);
    let label = card.as_ref().map_or("Add to Sales", |_| "In Sales");
    let start = move |_| match card.clone() {
        Some(card) => {
            pages.push(build_card_route(card));
        }
        None => is_open.set(true),
    };
    let title = desk.title.clone();
    let old = desk.clone();
    let on_added = move |(name, card): (String, (String, i64))| {
        answer.set(Some(Ok(save_number(&old, &card))));
        is_open.set(false);
        let action = ToastAction::build("Show it", move || {
            pages.push(build_card_route(card.clone()));
        });
        toasts.show_action(format!("{name} is on your board"), action);
    };
    rsx! {
        button { r#type: "button", class, aria_label: "{label}: {title}", onclick: start, "{label}" }
        if is_open() {
            ShowSalesPage { shop_id, desk, on_added, on_close: move |()| is_open.set(false) }
        }
    }
}
