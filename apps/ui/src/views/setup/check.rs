use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::browser::move_to_field;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::country_sheet::ShowCountrySheet;
use crate::views::setup::check_fields::ShowBrandLook;
use crate::views::setup::check_fields::ShowCountryField;
use crate::views::setup::check_fields::ShowDraftField;
use crate::views::setup::check_fields::ShowLanguageField;
use crate::views::setup::draft_save::use_draft_save;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::product_types::ShowProductTypes;
use crate::views::setup::setup_words::find_missing_field;
use crate::views::setup::setup_words::BrandField;
use crate::views::setup::state::use_setup;
use crate::views::setup::state::ShowPauseLink;

async fn find_next_step() -> SetupStep {
    match fetch_json::<Vec<String>>("/brand/rivals").await {
        Ok(names) if !names.is_empty() => SetupStep::Rivals,
        _ => SetupStep::Done,
    }
}

#[component]
pub fn ShowCheckPage(brand: Brand) -> Element {
    let mut setup = use_setup();
    let attempt = use_attempt();
    let has_site = brand.details.website.is_some();
    let save = use_draft_save(brand.details.clone());
    let mut is_open = use_signal(|| false);
    let mut missing = use_signal(|| None::<BrandField>);
    let finish = move |event: FormEvent| {
        event.prevent_default();
        missing.set(find_missing_field(&save.draft.peek()));
        if let Some(field) = missing() {
            move_to_field(field.id());
            return;
        }
        attempt.start(async move {
            let draft = save.stop().await;
            setup.save_step(SetupStep::Rivals, draft.clone()).await?;
            if find_next_step().await == SetupStep::Done {
                setup.save_step(SetupStep::Done, draft).await?;
            }
            Ok(())
        });
    };
    let detail = if has_site {
        "We filled this in from your website. Change anything that is wrong."
    } else {
        "We filled this in from your sentence. Change anything that is wrong."
    };
    rsx! {
        form { onsubmit: finish, novalidate: true,
            ShowAccountFrame {
                title: "Is this your brand?",
                detail,
                actions: rsx! {
                    ShowProblemBox { attempt }
                    p { class: "text-center text-sm text-muted-foreground", role: "status", "{(save.state)().text()}" }
                    ShowSubmitButton { label: "Looks right, show my ideas", is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| setup.step.set(SetupStep::Start), "Use another website" }
                    ShowPauseLink {}
                },
                ShowBrandLook { details: brand.details.clone() }
                ShowCheckFields { save, missing, is_open }
            }
        }
        if is_open() {
            ShowCountrySheet { on_close: move |()| is_open.set(false), on_save: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowCheckFields(
    save: DraftSave,
    missing: Signal<Option<BrandField>>,
    is_open: Signal<bool>,
) -> Element {
    let draft = (save.draft)();
    let find_problem = move |field: BrandField| missing().filter(|found| *found == field);
    rsx! {
        ShowDraftField { id: BrandField::Name.id(), label: "Brand name", value: draft.name.clone(), problem: find_problem(BrandField::Name),
            on_change: move |text| save.update(|draft| draft.name = text)
        }
        ShowDraftField { id: BrandField::Offer.id(), label: "What you sell", value: draft.offer.clone(), problem: find_problem(BrandField::Offer), is_long: true,
            on_change: move |text| save.update(|draft| draft.offer = text)
        }
        ShowProductTypes { save, problem: find_problem(BrandField::Types) }
        ShowCountryField { is_open }
        ShowLanguageField { save }
        ShowDraftField { id: "brand-buyers", label: "Who buys it (you can leave this empty)", value: draft.buyers.clone(),
            on_change: move |text| save.update(|draft| draft.buyers = text)
        }
        ShowDraftField { id: "brand-tone", label: "How you sound (you can leave this empty)", value: draft.tone.clone(), placeholder: "Friendly and practical",
            on_change: move |text| save.update(|draft| draft.tone = text)
        }
    }
}
