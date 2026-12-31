use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_ad_state;
use crate::views::ad_words::find_ad_versions;
use crate::views::ad_words::find_small_image;
use crate::views::dates::format_date;
use crate::views::folders::version_save::ShowSaveAllButton;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const FIRST_ROWS: usize = 3;

#[component]
pub fn ShowAdVersions(ad: Ad) -> Element {
    let Some(title) = find_ad_versions(&ad) else {
        return rsx! {};
    };
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "{title}" }
            ShowVersionList { id: ad.id.clone() }
        }
    }
}

#[component]
fn ShowVersionList(id: String) -> Element {
    let path = format!("/ads/{id}/versions");
    let versions = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<Ad>>(&path).await }
    });
    let mut is_open = use_signal(|| false);
    let rows = match versions.read().clone() {
        None => return rsx! { ShowLoadingRows {} },
        Some(Err(error)) => return rsx! { ShowErrorText { error } },
        Some(Ok(rows)) => rows,
    };
    let total = rows.len();
    let shown = if is_open() { total } else { FIRST_ROWS };
    let versions = rows.clone();
    rsx! {
        ShowSaveAllButton { ad_id: id.clone(), versions }
        div { class: "flex flex-col divide-y divide-border",
            for ad in rows.into_iter().take(shown) {
                ShowVersionRow { key: "{ad.id}", ad }
            }
        }
        if total > shown {
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| is_open.set(true), "Show all {total} versions" }
        }
    }
}

fn format_start(ad: &Ad) -> String {
    let find_day = |time: &str| format_date(time).unwrap_or_default();
    ad.started_at.as_deref().map_or_else(
        || format!("First seen on {}", find_day(&ad.created_at)),
        |start| format!("Started on {}", find_day(start)),
    )
}

#[component]
fn ShowVersionRow(ad: Ad) -> Element {
    let state = find_ad_state(&ad).unwrap_or_default();
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    rsx! {
        a { class: "flex min-h-16 items-center gap-4 py-3 hover:bg-muted/40", href: "{ad.source_url}", target: "_blank", rel: "noopener noreferrer",
            div { class: "size-14 shrink-0 overflow-hidden rounded-lg bg-muted",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
                }
            }
            div { class: "min-w-0 flex-1",
                p { class: "text-base font-semibold text-foreground", "{format_start(&ad)}" }
                p { class: "text-sm text-muted-foreground", "{state}" }
            }
            ShowIcon { name: IconName::ExternalLink, class: "size-5 text-muted-foreground" }
        }
    }
}
