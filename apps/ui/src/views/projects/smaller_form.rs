use dioxus::prelude::*;
use serde_json::json;

use crate::api::project_calls::create_card;
use crate::browser::move_to_field;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::projects::desk::use_desk;
use crate::views::publish::SECOND;

const NEW_FIELD: &str = "smaller-title";
const TITLE_SIZE: i64 = 120;

#[component]
pub fn ShowSmallerForm(main_id: String) -> Element {
    let mut is_open = use_signal(|| false);
    let open = move |_| {
        is_open.set(true);
        spawn(async move {
            crate::browser::wait_for_millis(50).await;
            move_to_field(NEW_FIELD);
        });
    };
    if is_open() {
        return rsx! { ShowOpenForm { main_id } };
    }
    rsx! {
        button { r#type: "button", class: "flex min-h-13 w-full cursor-pointer items-center gap-3 text-left text-base font-semibold text-foreground hover:underline", onclick: open,
            span { class: "grid size-6 shrink-0 place-items-center",
                ShowIcon { name: IconName::Plus, class: "size-4.5" }
            }
            "Add a smaller issue"
        }
    }
}

#[component]
fn ShowOpenForm(main_id: String) -> Element {
    let desk = use_desk();
    let attempt = use_attempt();
    let mut title = use_signal(String::new);
    let save = move |event: FormEvent| {
        event.prevent_default();
        let main_id = main_id.clone();
        attempt.start(async move {
            let project = desk.board.peek().project.clone();
            let status = project.statuses.first().map(|status| status.id.clone());
            let body = json!({ "title": title(), "status_id": status, "main_id": main_id });
            let card = create_card(&project.id, &body).await?;
            desk.save_card(card);
            title.set(String::new());
            move_to_field(NEW_FIELD);
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-3 pt-3", onsubmit: save,
            div { class: "flex gap-2",
                input { id: NEW_FIELD, class: "{FIELD} min-w-0 flex-1", autocomplete: "off", aria_label: "Name of the smaller issue", placeholder: "Name of the smaller issue", maxlength: TITLE_SIZE, value: "{title}", oninput: move |event| title.set(event.value()) }
                div { class: "shrink-0",
                    button { r#type: "submit", class: SECOND, disabled: attempt.is_running(), "Add" }
                }
            }
            ShowProblemBox { attempt }
        }
    }
}
