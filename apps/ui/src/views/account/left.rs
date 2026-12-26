use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::left_account::load_left;
use crate::api::left_account::restore_account;
use crate::api::left_account::LeftAccount;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::session::Session;
use crate::api::session::Visit;
use crate::browser::open_address;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::leave_words::format_left_work;
use crate::views::account::leave_words::format_plan_after;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowSplashScreen;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::plan::BUTTON;

pub fn open_left_page(person: &Person) -> bool {
    let is_left = person.left_until.is_some();
    if is_left {
        open_address("/account-back");
    }
    is_left
}

pub fn open_visit(session: Session, person: Person) {
    if !open_left_page(&person) {
        session.open(person);
    }
}

#[component]
pub fn ShowLeft() -> Element {
    let pages = use_navigator();
    let visit = (use_session().visit)();
    let is_person = matches!(visit, Visit::Person(_));
    use_effect(use_reactive!(|is_person| {
        if is_person {
            pages.replace(Route::Dashboard {});
        }
    }));
    match visit {
        Visit::Visitor => rsx! { ShowLeftAccount {} },
        _ => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowLeftAccount() -> Element {
    let pages = use_navigator();
    let answer = use_api(load_left);
    let found = answer.read().clone();
    let is_missing = matches!(&found, Some(Err(error)) if error.is_signed_out());
    use_effect(use_reactive!(|is_missing| {
        if is_missing {
            pages.replace(Route::LogIn {});
        }
    }));
    match found {
        Some(Ok(left)) => rsx! { ShowLeftWork { left } },
        Some(Err(error)) if !is_missing => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        _ => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowLeftWork(left: LeftAccount) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let name = format_brand_name(left.name.as_deref()).to_string();
    let restore = move |_| {
        attempt.start(async move {
            restore_account().await?;
            open_address("/");
            Ok(())
        });
    };
    let close = move |_| {
        attempt.start(async move {
            session.close().await?;
            open_address("/");
            Ok(())
        });
    };
    rsx! {
        ShowAccountFrame {
            title: "Your account is still here",
            detail: "You deleted it on {left.left_on}. You can bring it back until {left.last_day}",
            has_bar: true,
            actions: rsx! {
                ShowProblemBox { attempt }
                button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: restore, "Bring my account back" }
                button { r#type: "button", class: TEXT_LINK, disabled: attempt.is_running(), onclick: close, "Log out" }
            },
            if left.brands > 0 {
                ShowLeftBrand { left, name }
            }
        }
    }
}

#[component]
fn ShowLeftBrand(left: LeftAccount, name: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowBrandMark { name: name.clone(), color: left.color.clone() }
            div { class: "flex min-w-0 flex-1 flex-col",
                h2 { class: "break-words text-[1.0625rem] font-semibold leading-6 text-foreground", "{name}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_left_work(&left)}" }
            }
        }
        p { class: "text-base leading-6 text-foreground/85", "{format_plan_after(left.paid_until.as_deref())}" }
    }
}
