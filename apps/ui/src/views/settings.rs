use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::session::Connection;
use crate::api::types::QueueStats;
use crate::api::types::Usage;
use crate::layout::use_theme;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::input::ShowInput;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::switch::ShowSwitch;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;

async fn validate_connection(connection: Connection, toasts: Toasts) {
    match fetch_json::<Usage>(ApiTarget::build_tenant_target(connection.clone(), "/usage")).await {
        Ok(_) => toasts.show(IconName::CircleCheck, "The connection works."),
        Err(error) => toasts.show(IconName::CircleAlert, format!("Connection: {error}")),
    }
    if !connection.has_admin_key() {
        return;
    }
    match fetch_json::<QueueStats>(ApiTarget::build_admin_target(
        connection,
        "/admin/queue/stats",
    ))
    .await
    {
        Ok(_) => toasts.show(IconName::CircleCheck, "The admin key works."),
        Err(error) => toasts.show(IconName::CircleAlert, format!("Admin key: {error}")),
    }
}

#[component]
pub fn ShowSettings() -> Element {
    rsx! {
        ShowPageHeader { title: "Settings", description: "The API connection and the look of the dashboard." }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            if let Some(connection) = (use_session().connection)() {
                ShowConnectionCard { connection }
            }
            ShowPreferenceCard {}
        }
    }
}

#[component]
fn ShowConnectionCard(connection: Connection) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let mut api_url = use_signal(|| connection.api_url.clone());
    let mut api_key = use_signal(|| connection.api_key.clone());
    let mut admin_key = use_signal(|| connection.admin_key.clone());
    let build_connection = move || Connection {
        api_url: api_url().trim().to_string(),
        api_key: api_key().trim().to_string(),
        admin_key: admin_key().trim().to_string(),
    };
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Server, title: "API connection" } }
            ShowCardContent { class: "space-y-4",
                ShowField { label: "API base URL (used with your own key)",
                    ShowInput { value: "{api_url}", oninput: move |event: FormEvent| api_url.set(event.value()) }
                }
                ShowField { label: "API key",
                    ShowSecretInput { value: api_key(), placeholder: "Leave empty to use the research tenant", on_change: move |value| api_key.set(value) }
                }
                ShowField { label: "Admin key (for Metrics)",
                    ShowSecretInput { value: admin_key(), placeholder: "Leave empty if you do not have it", on_change: move |value| admin_key.set(value) }
                }
                p { class: "text-xs text-muted-foreground", "Without an API key, the dashboard uses the research tenant through kilat.app. The keys stay in the local storage of this browser. The browser sends them only to the API URL above." }
                div { class: "flex gap-2",
                    ShowButton { onclick: move |_| { session.save(build_connection()); toasts.show(IconName::Check, "Saved the connection."); },
                        ShowIcon { name: IconName::Check }
                        "Save"
                    }
                    ShowButton { variant: ButtonVariant::Outline, onclick: move |_| { spawn(validate_connection(build_connection(), toasts)); },
                        ShowIcon { name: IconName::Activity }
                        "Test"
                    }
                }
            }
        }
    }
}

#[component]
fn ShowSecretInput(
    value: String,
    placeholder: &'static str,
    on_change: EventHandler<String>,
) -> Element {
    let mut is_shown = use_signal(|| false);
    let field_type = if is_shown() { "text" } else { "password" };
    let eye = if is_shown() {
        IconName::EyeOff
    } else {
        IconName::Eye
    };
    rsx! {
        div { class: "relative",
            ShowInput { input_type: field_type, value: "{value}", placeholder, class: "pr-10", oninput: move |event: FormEvent| on_change.call(event.value()) }
            button {
                class: "absolute right-3 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground",
                onclick: move |_| is_shown.set(!is_shown()),
                ShowIcon { name: eye }
            }
        }
    }
}

#[component]
fn ShowPreferenceCard() -> Element {
    let theme = use_theme();
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Sliders, title: "Preferences" } }
            ShowCardContent {
                div { class: "flex items-center gap-3 py-2",
                    ShowIcon { name: IconName::Sun, class: "text-muted-foreground" }
                    div { class: "flex-1",
                        p { class: "text-sm font-medium text-foreground", "Light theme" }
                        p { class: "text-xs text-muted-foreground", "Use a light background." }
                    }
                    ShowSwitch { is_on: (theme.is_light)(), on_toggle: move |is_on| theme.set_light(is_on) }
                }
            }
        }
    }
}

#[component]
fn ShowSectionTitle(icon: IconName, title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            div { class: "text-muted-foreground", ShowIcon { name: icon } }
            h3 { class: "font-semibold", "{title}" }
        }
    }
}

#[component]
fn ShowField(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "space-y-2",
            p { class: "text-sm font-medium text-foreground", "{label}" }
            {children}
        }
    }
}
