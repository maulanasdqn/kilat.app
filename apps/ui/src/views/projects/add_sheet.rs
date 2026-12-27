use dioxus::prelude::*;
use serde_json::json;

use crate::api::project_calls::create_card;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::ui::icon::IconName;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::projects::card_sheets::ShowLineField;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::words::format_number;
use crate::views::projects::words::get_card_words;
use crate::views::projects::words::parse_value;
use crate::views::publish::MAIN;

#[derive(Clone, Copy, PartialEq)]
struct CardForm {
    status_id: Signal<String>,
    title: Signal<String>,
    value: Signal<String>,
    contact: Signal<String>,
    email: Signal<String>,
    attempt: Attempt,
}

impl CardForm {
    fn save(self, desk: Desk, on_saved: impl FnOnce(ProjectCard) + 'static) {
        self.attempt.start(async move {
            let value = parse_value(&self.value.peek());
            let value = value.map_err(|text| Problem::build(text, ""))?;
            let body = json!({
                "status_id": (self.status_id)(), "title": (self.title)(), "value": value,
                "contact": (self.contact)(), "email": (self.email)(),
            });
            let project = desk.get_project();
            let card = create_card(&project.id, &body).await?;
            desk.save_card(card.clone());
            desk.close();
            on_saved(card);
            Ok(())
        });
    }
}

fn show_saved((desk, toasts): (Desk, Toasts), card: ProjectCard) {
    if desk.build_view().has_card(&card) {
        let number = format_number(&desk.get_project(), &card);
        toasts.show(IconName::CircleCheck, format!("{number} is on the board"));
        return;
    }
    let text = format!("{} is on the board. The filter hides it", card.title);
    let action = ToastAction::build("Show it", move || desk.show_hidden(card.id.clone()));
    toasts.show_action(text, action);
}

#[component]
pub fn ShowAddSheet(status_id: String) -> Element {
    let desk = use_desk();
    let toasts = use_toasts();
    let project = desk.get_project();
    let words = get_card_words(project.template);
    let form = CardForm {
        status_id: use_signal(|| status_id),
        title: use_signal(String::new),
        value: use_signal(String::new),
        contact: use_signal(String::new),
        email: use_signal(String::new),
        attempt: use_attempt(),
    };
    let on_close = move |()| desk.close();
    let save = move |event: FormEvent| {
        event.prevent_default();
        form.save(desk, move |card| show_saved((desk, toasts), card));
    };
    rsx! {
        ShowSheet { label: words.add, place: SheetPlace::Front, on_close,
            ShowSheetHead { title: words.add, on_close }
            form { class: "flex flex-col gap-4", onsubmit: save,
                ShowLineField { id: "card-title", label: words.title, value: form.title }
                if project.template == ProjectTemplate::Sales {
                    ShowLineField { id: "card-value", label: "Value of the deal in {project.currency}", value: form.value, input_mode: "decimal" }
                    ShowLineField { id: "card-contact", label: "Contact", value: form.contact }
                    ShowLineField { id: "card-email", label: "Email of the contact", value: form.email, input_mode: "email" }
                }
                ShowStatusField { status_id: form.status_id }
                ShowProblemBox { attempt: form.attempt }
                button { r#type: "submit", class: MAIN, disabled: form.attempt.is_running(), "{words.add}" }
            }
        }
    }
}

#[component]
fn ShowStatusField(status_id: Signal<String>) -> Element {
    let desk = use_desk();
    let statuses = desk.get_project().statuses;
    rsx! {
        div { class: "space-y-2",
            label { r#for: "card-status", class: "block text-sm font-semibold text-foreground", "Status" }
            select { id: "card-status", class: FIELD, onchange: move |event| status_id.set(event.value()),
                for status in statuses {
                    option { key: "{status.id}", value: "{status.id}", selected: *status_id.read() == status.id, "{status.name}" }
                }
            }
        }
    }
}
