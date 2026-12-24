use dioxus::prelude::*;

use crate::api::client::fetch_text;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::browser::save_text_file;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::paged_list::build_list_path;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ListRequest;

const FIRST_PAGE: i64 = 1;

pub fn build_export_path(base: &str, filter_key: &str, controls: &ListControls) -> String {
    let export_base = format!("{base}/export");
    build_list_path(&ListRequest {
        base: &export_base,
        key: filter_key,
        source: &(controls.source)(),
        search: &(controls.search)(),
        page: FIRST_PAGE,
        extra: &(controls.extra)(),
    })
}

#[component]
pub fn ShowExportButton(
    base: &'static str,
    filter_key: &'static str,
    controls: ListControls,
    name: &'static str,
) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let start = move |_| {
        if is_running() {
            return;
        }
        let path = build_export_path(base, filter_key, &controls);
        is_running.set(true);
        spawn(async move {
            match fetch_text(ApiTarget::build_tenant_target(session.current(), &path)).await {
                Ok(text) => {
                    save_text_file(&format!("kilat-{name}.csv"), &text);
                    toasts.show(
                        IconName::CircleCheck,
                        format!("Exported the {name} as CSV."),
                    );
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    rsx! {
        ShowButton { variant: ButtonVariant::Outline, disabled: is_running(), onclick: start,
            ShowIcon { name: if is_running() { IconName::Loader } else { IconName::Download }, class: if is_running() { "animate-spin" } else { "" } }
            "Export CSV"
        }
    }
}

#[cfg(test)]
#[path = "export_button_tests.rs"]
mod tests;
