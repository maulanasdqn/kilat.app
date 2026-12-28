use dioxus::prelude::*;

use crate::api::card_emails::save_postal_address;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::publish::MAIN;

const POSTAL_FIELD: &str = "postal-address";
const ADDRESS_SIZE: i64 = 200;

#[component]
pub fn ShowPostalForm(
    old: Option<String>,
    must_ask_website: bool,
    on_saved: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let is_step = old.is_some() || must_ask_website;
    let mut address = use_signal(|| old.unwrap_or_default());
    let save = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            save_postal_address(&address()).await?;
            on_saved.call(());
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-6", onsubmit: save,
            div { class: "flex flex-col gap-1",
                h2 { class: "text-3xl font-bold leading-10 tracking-tight text-foreground", "Your postal address" }
                p { class: "text-base leading-6 text-muted-foreground", "US law asks for it in each email to a company. A registered PO box is good too" }
            }
            div { class: "flex flex-col gap-2",
                label { r#for: POSTAL_FIELD, class: "text-sm font-semibold text-foreground", "Address" }
                input { id: POSTAL_FIELD, class: FIELD, autocomplete: "street-address", placeholder: "14 Harbor Street, Portland, OR 97201", maxlength: ADDRESS_SIZE, value: "{address}", oninput: move |event| address.set(event.value()) }
            }
            ShowProblemBox { attempt }
            button { r#type: "submit", class: MAIN, disabled: attempt.is_running() || address.read().trim().is_empty(),
                if is_step { "Save the address" } else { "Save and write the email" }
            }
        }
    }
}
