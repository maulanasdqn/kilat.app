use dioxus::prelude::*;

use crate::api::customer_types::load_lost_customers;
use crate::api::customer_types::LostCustomer;
use crate::api::session::use_api;
use crate::browser::copy_to_clipboard;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::customers::words::format_last_visit;
use crate::views::customers::words::format_step;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const ROW: &str = "flex min-h-14 w-full flex-col justify-center gap-0.5 py-2 text-left";
const DETAIL: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";

#[component]
pub fn ShowLostPeople(month: String, title: String, on_close: EventHandler<()>) -> Element {
    let people = use_api(move || load_lost_customers(month.clone()));
    let copied = use_signal(String::new);
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            p { class: DETAIL, "Tap a person to copy the email address" }
            match &*people.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(people)) => rsx! {
                    ul { class: "divide-y divide-border",
                        for (place , person) in people.iter().cloned().enumerate() {
                            li { key: "{place}", ShowLostPerson { person, copied } }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn ShowLostPerson(person: LostCustomer, copied: Signal<String>) -> Element {
    let mut copied = copied;
    let visit = format_last_visit(&person);
    let detail = format!("{}. {visit}", format_step(person.step));
    let Some(email) = person.email else {
        return rsx! {
            div { class: ROW,
                span { class: "text-base font-semibold text-foreground", "Left kilat" }
                span { class: DETAIL, "{detail}" }
            }
        };
    };
    let is_copied = copied() == email;
    let address = email.clone();
    rsx! {
        button { r#type: "button", class: "{ROW} cursor-pointer rounded-lg hover:bg-muted/60",
            onclick: move |_| {
                copy_to_clipboard(&address);
                copied.set(address.clone());
            },
            span { class: "flex w-full items-baseline justify-between gap-3",
                span { class: "min-w-0 text-base font-semibold text-foreground [overflow-wrap:anywhere]", "{email}" }
                span { class: "shrink-0 text-[0.9375rem] font-semibold text-foreground", role: "status",
                    if is_copied {
                        "Copied"
                    }
                }
            }
            span { class: DETAIL, "{detail}" }
        }
    }
}
