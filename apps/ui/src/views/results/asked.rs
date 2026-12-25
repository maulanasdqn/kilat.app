use dioxus::prelude::*;

use crate::api::result_types::load_asked_result;
use crate::api::result_types::ResultRow;
use crate::api::session::use_api;
use crate::route::Route;
use crate::views::waiting::item::ShowWaitingItem;
use crate::views::waiting::waiting_words::WaitingItem;

fn build_item(row: &ResultRow) -> WaitingItem {
    let (name, place) = (&row.title, row.place.get_name());
    WaitingItem {
        title: "How did your post do?".to_string(),
        detail: format!("“{name}” on {place}, {}", row.day),
        label: "Add the numbers".to_string(),
        to: Route::OneResult {
            id: row.post_id.clone(),
            turn: row.turn.clone(),
        },
        image: row.image_source(),
        has_problem: false,
    }
}

#[component]
pub fn ShowAskedResult() -> Element {
    let asked = use_api(load_asked_result);
    let item = match &*asked.read() {
        Some(Ok(Some(row))) => build_item(row),
        _ => return rsx! {},
    };
    let title = item.title.clone();
    rsx! {
        section { class: "mt-4", aria_label: "{title}",
            ShowWaitingItem { item, is_first: true }
        }
    }
}
