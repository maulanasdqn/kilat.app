use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::session::use_session;
use crate::browser::load_page_again;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowLoadingCard() -> Element {
    rsx! {
        ShowCard { class: "flex items-center justify-center gap-2 py-16 text-sm text-muted-foreground",
            ShowIcon { name: IconName::Loader, class: "animate-spin" }
            "Loading"
        }
    }
}

pub const ASK_OWNER: &str = "Ask the owner of this workspace to choose a plan";
const AGAIN: &str = "min-h-11 cursor-pointer rounded-lg border border-foreground/40 px-4 \
    text-base font-semibold text-foreground hover:bg-background disabled:cursor-not-allowed \
    disabled:opacity-60";
const SKELETON_ROWS: usize = 6;
const PLANS_LINK: &str =
    "flex min-h-13 w-full items-center justify-center rounded-lg bg-primary px-4 \
    text-base font-semibold text-primary-foreground hover:bg-primary/85";

static GREY_LISTS: GlobalSignal<usize> = Signal::global(|| 0);

pub fn has_grey_list() -> bool {
    GREY_LISTS() > 0
}

fn use_grey_count() {
    let is_counted = use_hook(|| Rc::new(Cell::new(false)));
    let has_count = is_counted.clone();
    use_effect(move || {
        is_counted.set(true);
        *GREY_LISTS.write() += 1;
    });
    use_drop(move || {
        if has_count.get() {
            *GREY_LISTS.write() -= 1;
        }
    });
}

#[component]
pub fn ShowLoadingRows() -> Element {
    use_grey_count();
    rsx! {
        div { class: "motion-stagger divide-y divide-border/60",
            for row in 0..SKELETON_ROWS {
                div { key: "{row}", class: "flex items-center gap-3 p-3",
                    div { class: "skeleton size-10 rounded-md" }
                    div { class: "flex-1 space-y-2",
                        div { class: "skeleton h-3 w-2/3 rounded" }
                        div { class: "skeleton h-2.5 w-1/3 rounded" }
                    }
                    div { class: "skeleton h-3 w-16 rounded" }
                }
            }
        }
    }
}

#[component]
pub fn ShowSplashScreen() -> Element {
    rsx! {
        div { class: "grid min-h-dvh place-items-center",
            ShowIcon { name: IconName::Loader, class: "size-6 animate-spin text-muted-foreground" }
        }
    }
}

#[component]
pub fn ShowErrorCard(error: ApiError) -> Element {
    let text = error.to_string();
    rsx! {
        ShowCard {
            ShowEmptyState { icon: IconName::CircleAlert, title: "This did not work", description: text }
            if error.is_signed_out() {
                div { class: "-mt-10 flex justify-center pb-10",
                    a { href: "/log-in", class: "inline-flex h-8 items-center rounded-md bg-primary px-3 text-sm font-medium text-primary-foreground hover:bg-primary/85", "Log in" }
                }
            }
        }
    }
}

#[component]
pub fn ShowPlansLink() -> Element {
    if use_session().can_choose_plan() {
        return rsx! {
            Link { to: Route::Plans {}, class: PLANS_LINK, "See the plans" }
        };
    }
    rsx! {
        p { class: "text-base font-semibold leading-6 text-foreground", "{ASK_OWNER}" }
    }
}

#[component]
fn ShowServerFault(error: ApiError) -> Element {
    let mut is_running = use_signal(|| false);
    let load = move |_| async move {
        is_running.set(true);
        load_page_again().await;
        is_running.set(false);
    };
    rsx! {
        div { role: "status", class: "flex flex-col items-start gap-4 rounded-lg bg-muted p-5",
            p { class: "text-base leading-6 text-foreground", "{error}" }
            button { r#type: "button", class: AGAIN, disabled: is_running(), onclick: load, "Try again" }
        }
    }
}

#[component]
pub fn ShowErrorText(error: ApiError, #[props(default = true)] can_load: bool) -> Element {
    let session = use_session();
    if session.has_plan() && error.is_quota() {
        return rsx! {
            div { role: "status", class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
                p { class: "text-base leading-6 text-foreground", "{error}" }
                ShowPlansLink {}
            }
        };
    }
    if can_load && error.is_server_fault() {
        return rsx! { ShowServerFault { error } };
    }
    rsx! {
        div { class: "flex items-start gap-2 rounded-md border border-border p-3 text-sm text-destructive",
            ShowIcon { name: IconName::CircleAlert, class: "mt-0.5" }
            span { "{error}" }
        }
    }
}

pub fn build_stat_value<T>(
    state: Option<&Result<T, ApiError>>,
    read: impl Fn(&T) -> String,
) -> String {
    match state {
        Some(Ok(value)) => read(value),
        Some(Err(_)) => "-".to_string(),
        None => "...".to_string(),
    }
}
