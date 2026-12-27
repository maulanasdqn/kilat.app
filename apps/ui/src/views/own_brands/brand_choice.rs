use dioxus::prelude::*;

use crate::api::credit_calls::load_plan_move;
use crate::api::credit_calls::start_plan_move;
use crate::api::credit_types::PlanKind;
use crate::api::own_brand_calls::load_brand_choice;
use crate::api::own_brand_calls::open_own_brand;
use crate::api::own_brand_calls::save_brand_choice;
use crate::api::own_brand_types::BrandChoice;
use crate::api::own_brand_types::ChoiceBrand;
use crate::api::session::use_api;
use crate::browser::open_address;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::own_brands::choice_words::format_choice_line;
use crate::views::own_brands::choice_words::format_choice_loss;
use crate::views::own_brands::choice_words::format_month_posts;
use crate::views::own_brands::choice_words::format_old_plan;
use crate::views::own_brands::OWN_BRANDS;
use crate::views::plan::format_plan_name;
use crate::views::plan::BUTTON;

const TEXT: &str = "text-base leading-6 text-muted-foreground";
const ROW: &str = "flex cursor-pointer items-center gap-4 rounded-lg border-2 bg-muted px-4 py-3 \
    focus-within:ring-2 focus-within:ring-ring";

#[component]
pub fn ShowBrandChoice() -> Element {
    let answer = use_api(load_brand_choice);
    let found = answer.read().clone();
    let is_over = matches!(&found, Some(Err(error)) if error.is_missing());
    use_effect(move || {
        if matches!(&*answer.read(), Some(Err(error)) if error.is_missing()) {
            navigator().replace(OWN_BRANDS);
        }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-5",
            ShowBackLink { to: Route::Credits {}, label: "Back" }
            match found {
                Some(Ok(choice)) => rsx! { ShowChoice { choice } },
                Some(Err(error)) if !is_over => rsx! { ShowErrorText { error } },
                _ => rsx! { ShowLoadingRows {} },
            }
        }
    }
}

#[component]
fn ShowChoice(choice: BrandChoice) -> Element {
    let first = choice.find_first();
    let mut chosen = use_signal(move || first);
    let line = format_choice_line(&choice);
    let loss = format_choice_loss(&choice, &chosen());
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { id: "choice-title", class: "text-3xl font-bold tracking-tight text-foreground", "Which brand do you go on with?" }
            p { class: TEXT, "{line}" }
        }
        div { role: "radiogroup", aria_labelledby: "choice-title", class: "flex flex-col gap-2",
            for brand in choice.brands.clone() {
                ShowBrandRow { key: "{brand.id}", is_chosen: brand.id == chosen(), brand, on_choice: move |id| chosen.set(id) }
            }
        }
        div { class: "flex flex-col gap-1",
            if let Some(loss) = loss {
                p { role: "status", class: "text-base leading-6 text-warning", "{loss}" }
            }
            p { class: TEXT, "The other brands wait for you. You can still read and download their posts" }
        }
        ShowChoiceActions { choice, chosen_id: chosen() }
    }
}

#[component]
fn ShowBrandRow(brand: ChoiceBrand, is_chosen: bool, on_choice: EventHandler<String>) -> Element {
    let name = format_brand_name(brand.name.as_deref()).to_string();
    let line = format_month_posts(&brand);
    let (border, mark) = if is_chosen {
        ("border-foreground", "border-foreground bg-foreground")
    } else {
        ("border-muted", "border-foreground/60")
    };
    rsx! {
        label { class: "relative {ROW} {border}",
            input { class: "sr-only", r#type: "radio", name: "brand", checked: is_chosen, onchange: move |_| on_choice.call(brand.id.clone()) }
            ShowBrandMark { name: name.clone(), color: brand.color, class: "size-10 text-lg" }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{name}" }
                span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line}" }
            }
            span { class: "grid size-6 shrink-0 place-items-center rounded-full border-2 {mark}", aria_hidden: true,
                if is_chosen {
                    span { class: "size-2.5 rounded-full bg-background" }
                }
            }
        }
    }
}

#[component]
fn ShowChoiceActions(choice: BrandChoice, chosen_id: String) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let mut brands = choice.brands.iter();
    let name = brands.find(|brand| brand.id == chosen_id);
    let name = format_brand_name(name.and_then(|brand| brand.name.as_deref())).to_string();
    let has_started = choice.last_day.is_none();
    let done = format!("You go on with {name}");
    let save = move |_| {
        let (id, done) = (chosen_id.clone(), done.clone());
        attempt.start(async move {
            save_brand_choice(&id).await?;
            if has_started {
                open_own_brand(&id).await?;
                open_address("/settings/brands");
                return Ok(());
            }
            toasts.show(IconName::Check, done);
            navigator().push(OWN_BRANDS);
            Ok(())
        });
    };
    rsx! {
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: "{BUTTON} min-h-14 h-auto py-2", disabled: attempt.is_running(), onclick: save, "Go on with {name}" }
            }
            if let (Some(plan), Some(label)) = (choice.old_plan, format_old_plan(&choice)) {
                ShowStay { plan, label, attempt }
            }
        }
    }
}

#[component]
fn ShowStay(plan: PlanKind, label: String, attempt: Attempt) -> Element {
    let toasts = use_toasts();
    let stay = move |_| {
        attempt.start(async move {
            let wanted = load_plan_move(plan, false).await?;
            start_plan_move(&wanted).await?;
            let name = format_plan_name(plan);
            toasts.show(IconName::Check, format!("You stay on {name}"));
            navigator().push(OWN_BRANDS);
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: TEXT_LINK, disabled: attempt.is_running(), onclick: stay, "{label}" }
    }
}
