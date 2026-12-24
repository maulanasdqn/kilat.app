use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandRequest;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::session::use_api;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::setup::product_types::ShowChip;
use crate::views::setup::setup_words::change_choice;
use crate::views::setup::setup_words::format_rivals_action;
use crate::views::setup::setup_words::MAX_RIVALS;
use crate::views::setup::state::use_setup;

#[component]
pub fn ShowRivalsPage(brand: Brand) -> Element {
    let mut setup = use_setup();
    let attempt = use_attempt();
    let mut chosen = use_signal(Vec::<String>::new);
    let details = use_signal(|| brand.details);
    let names = use_api(|| fetch_json::<Vec<String>>("/brand/rivals"));
    let finish = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            for brand in chosen() {
                send_quiet("/brands/followed", &BrandRequest { brand }).await?;
            }
            setup.save_step(SetupStep::Done, details()).await?;
            Ok(())
        });
    };
    let is_full = chosen.read().len() >= MAX_RIVALS;
    rsx! {
        form { onsubmit: finish,
            ShowAccountFrame {
                title: "Who do you compete with?",
                detail: "These brands sell the same things. Tap up to 3, and we show their ads first.",
                actions: rsx! {
                    ShowProblemBox { attempt }
                    ShowSubmitButton { label: format_rivals_action(chosen.read().len()), is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| setup.step.set(SetupStep::Check), "Back to my brand" }
                },
                match &*names.read() {
                    None => rsx! { ShowLoadingRows {} },
                    Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                    Some(Ok(names)) => rsx! {
                        div { class: "flex flex-wrap gap-3", role: "group", aria_label: "Brands",
                            for name in names.iter().cloned() {
                                ShowChip { key: "{name}", name: name.clone(), is_chosen: chosen.read().contains(&name), is_disabled: is_full,
                                    on_pick: move |name: String| change_choice(&mut chosen.write(), &name, MAX_RIVALS)
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
