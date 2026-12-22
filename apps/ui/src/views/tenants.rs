use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::sample::list_tenants;
use crate::sample::TenantSample;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::switch::Switch;
use crate::ui::toast::use_toasts;

const VISIBLE_KEY_CHARS: usize = 8;

fn build_masked_key(api_key: &str) -> String {
    let start: String = api_key.chars().take(VISIBLE_KEY_CHARS).collect();
    format!("{start}••••••••")
}

fn format_count(count: u32) -> String {
    let digits = count.to_string();
    let mut grouped = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn build_initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect()
}

#[component]
pub fn Tenants() -> Element {
    rsx! {
        PageHeader { title: "Tenants", description: "The accounts that use the API, with their keys and plans." }
        div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
            for tenant in list_tenants() {
                TenantCard { key: "{tenant.name}", tenant }
            }
        }
    }
}

#[component]
fn TenantCard(tenant: TenantSample) -> Element {
    let toasts = use_toasts();
    let mut is_active = use_signal(|| tenant.is_active);
    let name = tenant.name;
    rsx! {
        Card { class: "group p-5 animate-in fade-in duration-300",
            div { class: "flex items-start justify-between",
                div { class: "flex items-center gap-3",
                    div { class: "grid size-9 place-items-center rounded-md border border-border bg-muted text-xs font-medium text-foreground",
                        "{build_initials(name)}"
                    }
                    div {
                        p { class: "font-semibold text-foreground", "{name}" }
                        p { class: "text-xs text-muted-foreground", "{tenant.email}" }
                    }
                }
                Switch {
                    is_on: is_active(),
                    on_toggle: move |is_on: bool| {
                        is_active.set(is_on);
                        let state = if is_on { "on" } else { "off" };
                        toasts.show(IconName::Users, format!("{name} is {state}."));
                    },
                }
            }
            div { class: "mt-4 flex items-center gap-2",
                Badge { variant: BadgeVariant::Default, "{tenant.plan}" }
                if is_active() {
                    Badge { variant: BadgeVariant::Success, has_dot: true, "active" }
                } else {
                    Badge { variant: BadgeVariant::Secondary, has_dot: true, "paused" }
                }
                span { class: "ml-auto text-xs text-muted-foreground", "{format_count(tenant.request_count)} requests" }
            }
            ApiKeyField { api_key: tenant.api_key.to_string() }
        }
    }
}

#[component]
fn ApiKeyField(api_key: String) -> Element {
    let toasts = use_toasts();
    let mut is_shown = use_signal(|| false);
    let shown_text = if is_shown() {
        api_key.clone()
    } else {
        build_masked_key(&api_key)
    };
    let eye = if is_shown() {
        IconName::EyeOff
    } else {
        IconName::Eye
    };
    rsx! {
        div { class: "mt-4 flex items-center gap-2 rounded-md border border-border bg-background/60 px-3 py-2",
            Icon { name: IconName::Key, class: "text-muted-foreground" }
            code { class: "flex-1 truncate font-mono text-xs text-foreground", "{shown_text}" }
            button {
                class: "text-muted-foreground transition-colors hover:text-foreground",
                title: "Show or hide the key",
                onclick: move |_| is_shown.set(!is_shown()),
                Icon { name: eye }
            }
            button {
                class: "text-muted-foreground transition-colors hover:text-foreground",
                title: "Copy the key",
                onclick: move |_| {
                    copy_to_clipboard(&api_key);
                    toasts.show(IconName::Copy, "Copied the API key.");
                },
                Icon { name: IconName::Copy }
            }
        }
    }
}
