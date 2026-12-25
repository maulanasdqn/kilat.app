use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::result_types::load_asked_result;
use crate::api::result_types::stop_question;
use crate::api::result_types::ResultRow;
use crate::api::session::use_api;
use crate::browser::move_to_title;
use crate::route::Route;
use crate::views::results::saved_way::TEXT_BUTTON;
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
        late: Vec::new(),
    }
}

#[component]
pub fn ShowAskedResult() -> Element {
    let asked = use_api(load_asked_result);
    let mut is_closed = use_signal(|| false);
    let row = match &*asked.read() {
        Some(Ok(Some(row))) if !is_closed() => row.clone(),
        _ => return rsx! {},
    };
    let item = build_item(&row);
    let stop = move |_| {
        let row = row.clone();
        is_closed.set(true);
        move_to_title();
        spawn_forever(async move {
            let _ = stop_question(&row.post_id, &row.turn).await;
        });
    };
    let title = item.title.clone();
    rsx! {
        section { class: "mt-4", aria_label: "{title}",
            ShowWaitingItem { item, is_first: true,
                button { r#type: "button", class: TEXT_BUTTON, onclick: stop, "Not now" }
            }
        }
    }
}
