use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::route::Route;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn LoadingCard() -> Element {
    rsx! {
        Card { class: "flex items-center justify-center gap-2 py-16 text-sm text-muted-foreground",
            Icon { name: IconName::Loader, class: "animate-spin" }
            "Loading from the API"
        }
    }
}

#[component]
pub fn ErrorCard(error: ApiError) -> Element {
    let is_missing_key = matches!(error, ApiError::MissingKey | ApiError::MissingAdminKey);
    let text = error.to_string();
    rsx! {
        Card {
            EmptyState { icon: IconName::CircleAlert, title: "The request failed", description: text }
            if is_missing_key {
                div { class: "-mt-10 flex justify-center pb-10",
                    Link { to: Route::Settings {}, class: "inline-flex h-8 items-center gap-1.5 rounded-md bg-primary px-3 text-sm font-medium text-primary-foreground hover:bg-primary/85",
                        Icon { name: IconName::Key, class: "size-3.5" }
                        "Open Settings"
                    }
                }
            }
        }
    }
}

#[component]
pub fn ErrorText(error: ApiError) -> Element {
    rsx! {
        div { class: "flex items-start gap-2 rounded-md border border-border p-3 text-sm text-destructive",
            Icon { name: IconName::CircleAlert, class: "mt-0.5" }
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
