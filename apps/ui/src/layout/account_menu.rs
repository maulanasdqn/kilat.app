use dioxus::prelude::*;

use crate::api::open_edit::save_open_edit;
use crate::api::session::use_session;
use crate::browser::move_to_field;
use crate::layout::sidebar::ShowTeamLinks;
use crate::layout::theme::use_theme;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowCloseButton;
use crate::ui::sheet::ShowSheet;
use crate::ui::toast::use_toasts;
use crate::views::account::help_words::find_help_page;
use crate::views::own_brands::format_brand_name;
use crate::views::ShowBrandLink;
use crate::views::ShowBrandMark;

const BUTTON: &str = "account-button";
const ROW: &str =
    "flex min-h-11 w-full cursor-pointer items-center text-left text-base text-foreground hover:underline";

pub fn find_initial(email: &str) -> String {
    let first = email.chars().next().unwrap_or('k');
    first.to_uppercase().collect()
}

fn find_email() -> String {
    let person = use_session().person();
    person.map(|person| person.email).unwrap_or_default()
}

#[component]
fn ShowAccountMark() -> Element {
    let initial = find_initial(&find_email());
    rsx! {
        span { class: "grid size-9 shrink-0 place-items-center rounded-lg bg-primary text-base font-bold text-primary-foreground", "{initial}" }
    }
}

#[component]
fn ShowOpenMark() -> Element {
    let session = use_session();
    let person = session.person().filter(|_| session.has_brands());
    let Some(brand) = person.map(|person| person.brand) else {
        return rsx! { ShowAccountMark {} };
    };
    rsx! { ShowBrandMark { name: brand.brand_name.unwrap_or_default(), color: brand.brand_color, class: "size-9 text-base" } }
}

fn find_open_brand() -> Option<String> {
    let session = use_session();
    let person = session.person().filter(|_| session.count_brands() > 1)?;
    Some(format_brand_name(person.brand.brand_name.as_deref()).to_string())
}

fn format_account_label(brand: Option<&str>, email: &str) -> String {
    let brand = brand.map(|brand| format!("{brand}. ")).unwrap_or_default();
    format!("{brand}Your account, {email}")
}

#[component]
pub fn ShowAccountRow() -> Element {
    let mut is_open = use_signal(|| false);
    let email = find_email();
    let has_brands = use_session().has_brands();
    let brand = find_open_brand();
    let label = format_account_label(brand.as_deref(), &email);
    let title = brand.clone();
    let close = use_callback(move |()| {
        is_open.set(false);
        move_to_field(BUTTON);
    });
    let on_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape && is_open() {
            close.call(());
        }
    };
    rsx! {
        div { class: "relative w-full", onkeydown: on_key,
            button { id: BUTTON, class: "motion-press group flex w-full cursor-pointer flex-col items-center gap-1 rounded-xl py-1 outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring", title, aria_expanded: is_open(), aria_label: label, onclick: move |_| is_open.toggle(),
                span { class: "grid size-10 place-items-center rounded-xl ring-border transition-shadow group-hover:ring-2", ShowOpenMark {} }
                if let Some(brand) = brand.as_ref() {
                    span { class: "line-clamp-2 w-full break-words px-1 text-center text-[0.6875rem] font-medium leading-4 text-foreground", "{brand}" }
                }
            }
            if is_open() {
                div { class: "fixed inset-0 z-30", onclick: move |_| is_open.set(false) }
                div { class: "motion-fade absolute bottom-0 left-full z-40 ml-3 w-72 rounded-xl border border-border bg-card px-4 py-3 shadow-lg",
                    if has_brands {
                        div { class: "mb-1 border-b border-border pb-3", ShowBrandLink { on_open: move |()| is_open.set(false) } }
                    }
                    p { class: "truncate py-1 text-sm text-muted-foreground", "{email}" }
                    ShowAccountLinks { on_pick: move |()| is_open.set(false) }
                }
            }
        }
    }
}

#[component]
pub fn ShowAccountButton() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        button { class: "grid size-11 cursor-pointer place-items-center lg:hidden", aria_label: "Your account", aria_expanded: is_open(), onclick: move |_| is_open.set(true), ShowOpenMark {} }
        if is_open() {
            ShowAccountSheet { on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowAccountSheet(on_close: EventHandler<()>) -> Element {
    let session = use_session();
    let is_team = session.is_team();
    let email = find_email();
    rsx! {
        ShowSheet { label: "Your account", place: SheetPlace::Full, on_close,
            div { class: "flex items-center gap-3",
                if session.has_brands() {
                    ShowBrandLink { on_open: on_close }
                } else {
                    ShowAccountMark {}
                    p { class: "min-w-0 flex-1 truncate text-base font-bold text-foreground", "{email}" }
                }
                ShowCloseButton { on_close }
            }
            ShowAccountLinks { on_pick: on_close }
            div { class: "flex-1" }
            if is_team {
                div { class: "-mx-3", onclick: move |_| on_close.call(()), ShowTeamLinks {} }
            }
        }
    }
}

#[component]
fn ShowAccountLinks(on_pick: EventHandler<()>) -> Element {
    let theme = use_theme();
    let session = use_session();
    let toasts = use_toasts();
    let is_light = theme.is_light();
    let has_plan = session.has_plan();
    let from = find_help_page(&use_route::<Route>());
    let close_session = move |_| {
        spawn(async move {
            let saved = save_open_edit().await;
            let closed = match saved {
                Ok(_) => session.close().await,
                Err(error) => Err(error),
            };
            if let Err(error) = closed {
                toasts.show(IconName::CircleAlert, error.to_string());
            }
        });
    };
    rsx! {
        div { class: "divide-y divide-border",
            Link { to: Route::Settings {}, class: "{ROW}", onclick: move |_| on_pick.call(()), "Settings" }
            if has_plan {
                Link { to: Route::Credits {}, class: "{ROW}", onclick: move |_| on_pick.call(()), "Plan and credits" }
            }
            Link { to: Route::Help { from }, class: "{ROW}", onclick: move |_| on_pick.call(()), "Get help" }
            button { class: "{ROW}", onclick: move |_| theme.set_light(!is_light), if is_light { "Use dark colors" } else { "Use light colors" } }
            button { class: "{ROW} text-muted-foreground", onclick: close_session, "Log out" }
        }
    }
}

#[cfg(test)]
#[path = "account_menu_tests.rs"]
mod tests;
