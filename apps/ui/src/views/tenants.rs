use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::session::Session;
use crate::api::types::CreateTenantRequest;
use crate::api::types::Tenant;
use crate::browser::copy_to_clipboard;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::input::ShowInput;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::format::format_time;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingCard;

const VISIBLE_KEY_CHARS: usize = 6;

fn build_masked_key(api_key: &str) -> String {
    let start: String = api_key.chars().take(VISIBLE_KEY_CHARS).collect();
    format!("{start}••••••••")
}

#[component]
pub fn ShowTenants() -> Element {
    let mut tenants = use_api(|connection| {
        fetch_json::<Vec<Tenant>>(ApiTarget::build_admin_target(connection, "/admin/tenants"))
    });
    rsx! {
        ShowPageHeader { title: "Tenants", description: "The accounts that use the API. This page needs the admin key." }
        ShowCreateTenantCard { on_created: move |()| tenants.restart() }
        match &*tenants.read() {
            None => rsx! { ShowLoadingCard {} },
            Some(Err(error)) => rsx! { ShowErrorCard { error: error.clone() } },
            Some(Ok(list)) => rsx! {
                div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
                    for tenant in list.clone() {
                        ShowTenantCard { key: "{tenant.id}", tenant }
                    }
                }
            },
        }
    }
}

#[derive(Clone, Copy)]
struct TenantForm {
    email: Signal<String>,
    failure: Signal<Option<ApiError>>,
    on_created: EventHandler<()>,
}

async fn create_tenant(mut form: TenantForm, session: Session, toasts: Toasts) {
    let body = CreateTenantRequest {
        email: (form.email)().trim().to_string(),
    };
    let target = ApiTarget::build_admin_target(session.current(), "/admin/tenants");
    match send_json::<_, Tenant>(target, &body).await {
        Ok(tenant) => {
            toasts.show(
                IconName::Users,
                format!("Created the tenant {}.", tenant.email),
            );
            form.email.set(String::new());
            form.failure.set(None);
            form.on_created.call(());
        }
        Err(error) => form.failure.set(Some(error)),
    }
}

#[component]
fn ShowCreateTenantCard(on_created: EventHandler<()>) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let mut email = use_signal(String::new);
    let failure = use_signal(|| None);
    let create = move |_| {
        let form = TenantForm {
            email,
            failure,
            on_created,
        };
        spawn(create_tenant(form, session, toasts));
    };
    rsx! {
        ShowCard { class: "space-y-3 p-4",
            div { class: "flex flex-col gap-3 sm:flex-row",
                ShowInput { placeholder: "name@example.com", value: "{email}", oninput: move |event: FormEvent| email.set(event.value()) }
                ShowButton { disabled: email().trim().is_empty(), onclick: create,
                    ShowIcon { name: IconName::Users }
                    "Create tenant"
                }
            }
            if let Some(error) = failure() {
                ShowErrorText { error }
            }
        }
    }
}

#[component]
fn ShowTenantCard(tenant: Tenant) -> Element {
    let (state_variant, state_text) = if tenant.active {
        (BadgeVariant::Success, "active")
    } else {
        (BadgeVariant::Secondary, "inactive")
    };
    rsx! {
        ShowCard { class: "space-y-4 p-5 animate-in fade-in duration-300",
            div { class: "flex items-start justify-between gap-2",
                div { class: "min-w-0",
                    p { class: "truncate font-semibold text-foreground", "{tenant.email}" }
                    p { class: "text-xs text-muted-foreground", "Since {format_time(&tenant.created_at)}" }
                }
                ShowBadge { variant: state_variant, has_dot: true, "{state_text}" }
            }
            div { class: "flex flex-wrap gap-2 text-xs text-muted-foreground",
                ShowBadge { "{tenant.plan}" }
                span { "{tenant.rate_limit_rpm} requests per minute" }
                span { "{tenant.concurrent_limit} at a time" }
            }
            ShowKeyRow { api_key: tenant.api_key.clone() }
        }
    }
}

#[component]
fn ShowKeyRow(api_key: String) -> Element {
    let toasts = use_toasts();
    let mut is_key_shown = use_signal(|| false);
    let shown_key = if is_key_shown() {
        api_key.clone()
    } else {
        build_masked_key(&api_key)
    };
    let eye = if is_key_shown() {
        IconName::EyeOff
    } else {
        IconName::Eye
    };
    rsx! {
        div { class: "flex items-center gap-2 rounded-md border border-border bg-background/60 p-2",
            ShowIcon { name: IconName::Key, class: "text-muted-foreground" }
            code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{shown_key}" }
            button { class: "text-muted-foreground hover:text-foreground", title: "Show the key", onclick: move |_| is_key_shown.set(!is_key_shown()),
                ShowIcon { name: eye, class: "size-3.5" }
            }
            button { class: "text-muted-foreground hover:text-foreground", title: "Copy the key", onclick: move |_| { copy_to_clipboard(&api_key); toasts.show(IconName::Copy, "Copied the key."); },
                ShowIcon { name: IconName::Copy, class: "size-3.5" }
            }
        }
    }
}
