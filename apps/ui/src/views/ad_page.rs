use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::ad_types::AdDetail;
use crate::api::ad_types::Technique;
use crate::api::early::use_page_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_list::ShowMissingPicture;
use crate::views::ad_more::ShowMoreAds;
use crate::views::ad_versions::ShowAdVersions;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_image;
use crate::views::ad_words::find_ad_state;
use crate::views::ad_words::find_ad_text;
use crate::views::ad_words::format_ad_run;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::list_ad_places;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::publish::SECOND;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_detail::sales::ShowSalesButton;
use crate::views::text_language::find_ad_language;

const COLUMNS: &str = "flex flex-col gap-7 lg:grid lg:grid-cols-[minmax(0,11fr)_minmax(0,13fr)] lg:items-start lg:gap-x-10 lg:gap-y-10";
const MEDIA: &str = "max-h-[70dvh] w-full rounded-lg bg-muted lg:max-h-[calc(100dvh-8.5rem)]";
const ACTIONS: &str = "order-last gap-3 lg:static lg:order-none lg:flex-row lg:border-0 lg:p-0";
const BLOCK_TITLE: &str = "text-lg font-bold leading-7 text-foreground";

#[component]
pub fn ShowAdPage(id: ReadSignal<String>) -> Element {
    let detail = use_page_api::<AdDetail>(move || format!("/ads/{id}"));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7 lg:max-w-6xl",
            ShowBackLink { to: Route::Ads { list: ListQuery::default() }, label: "Ads" }
            match &*detail.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    ShowMissingAd {}
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! { ShowAdBody { key: "{found.ad.id}", detail: found.clone() } },
            }
        }
    }
}

#[component]
pub fn ShowMissingAd() -> Element {
    rsx! {
        h1 { class: "text-2xl font-bold tracking-tight text-foreground", "kilat does not have this ad" }
        p { class: "text-muted-foreground", "The address can be wrong, or the ad is gone. Go back to all ads and search for the brand." }
    }
}

#[component]
fn ShowAdBody(detail: AdDetail) -> Element {
    let AdDetail { ad, technique } = detail;
    let text = find_ad_text(&ad);
    let lang = find_ad_language(&ad);
    let can_write = use_session().can_write();
    rsx! {
        div { class: "flex flex-col gap-10",
        div { class: COLUMNS,
            div { class: "lg:sticky lg:top-8", ShowAdMedia { ad: ad.clone() } }
            div { class: "contents lg:flex lg:flex-col lg:gap-6",
                ShowAdHead { ad: ad.clone() }
                ShowActionBar { class: ACTIONS,
                    if can_write {
                        div { class: "{MAIN_PART} w-full short:order-last short:w-auto",
                            Link { to: Route::MakeVersion { id: ad.id.clone() }, class: "flex h-12 w-full items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Make my version" }
                        }
                    }
                    div { class: "short:order-last lg:w-40 lg:shrink-0", ShowSaveButton { draft: build_ad_bookmark(&ad), look: SaveLook::Wide } }
                }
                if let Some(technique) = technique {
                    ShowReasons { technique }
                }
                ShowAdText { text, lang }
                ShowLandingRow { ad: ad.clone() }
                ShowAdVersions { ad: ad.clone() }
            }
        }
            if let Some(brand) = ad.brand.clone() {
                ShowMoreAds { brand, id: ad.id.clone() }
            }
        }
    }
}

#[component]
fn ShowAdHead(ad: Ad) -> Element {
    let lang = find_ad_language(&ad);
    let state = find_ad_state(&ad).map_or_else(String::new, |state| format!(". {state}"));
    let place = use_market().find_ad_place(&ad);
    let run = format_ad_run(&ad, &list_ad_places(&ad));
    rsx! {
        div { class: "-mt-3 flex flex-col gap-1 lg:mt-0",
            h1 { class: "break-words text-2xl font-bold leading-8 tracking-tight text-foreground", lang, "{format_ad_title(&ad)}" }
            p { class: "text-base leading-6 text-muted-foreground", "{run}{state}" }
            if let Some(place) = place {
                p { class: "text-base leading-6 text-muted-foreground", "{place}" }
            }
        }
    }
}

#[component]
fn ShowAdText(text: String, lang: Option<&'static str>) -> Element {
    rsx! {
        section { class: "flex flex-col gap-2",
            h2 { class: BLOCK_TITLE, "What the ad says" }
            if text.is_empty() {
                p { class: "text-base leading-[1.625rem] text-muted-foreground", "The source shows no text for this ad." }
            } else {
                p { class: "whitespace-pre-line break-words text-base leading-[1.625rem] text-foreground", lang, "{text}" }
            }
        }
    }
}

#[component]
fn ShowAdMedia(ad: Ad) -> Element {
    let alt = format!("Picture of the ad from {}", find_ad_brand(&ad));
    let image = find_ad_image(&ad);
    let mut is_broken = use_signal(|| false);
    let mut is_missing = use_signal(|| false);
    if let Some(video) = ad.video_url.clone().filter(|_| !is_broken()) {
        return rsx! {
            video { class: MEDIA, src: "{video}", poster: image, controls: true, playsinline: true, preload: "metadata", onerror: move |_| is_broken.set(true) }
        };
    }
    rsx! {
        if let Some(image) = image.filter(|_| !is_missing()) {
            img { class: "{MEDIA} object-contain", src: "{image}", alt, referrerpolicy: "no-referrer", onerror: move |_| is_missing.set(true) }
        } else {
            div { class: "h-[200px] rounded-lg bg-muted", ShowMissingPicture {} }
        }
    }
}

#[component]
fn ShowReasons(technique: Technique) -> Element {
    let rows = [
        ("The start", technique.hook),
        ("The offer", technique.offer),
        ("The last sentence", technique.call_to_action),
    ];
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            h2 { class: BLOCK_TITLE, "Why we think it works" }
            for (label, reason) in rows {
                div { key: "{label}", class: "flex flex-col gap-1 lg:flex-row lg:gap-4",
                    p { class: "text-sm font-medium text-muted-foreground lg:w-32 lg:shrink-0 lg:leading-6", "{label}" }
                    p { class: "text-base text-foreground", "{reason}" }
                }
            }
        }
    }
}

#[component]
fn ShowLandingRow(ad: Ad) -> Element {
    let Some(landing) = ad.landing_url.clone() else {
        return rsx! {};
    };
    let domain = ad.landing_domain.clone().unwrap_or_default();
    rsx! {
        div { class: "flex flex-col gap-2",
            a { class: "flex items-center gap-4 rounded-lg bg-muted p-4 hover:bg-muted/70", href: "{landing}", target: "_blank", rel: "noopener noreferrer",
                div { class: "min-w-0 flex-1",
                    p { class: "text-base font-semibold text-foreground", "See where it leads" }
                    p { class: "truncate text-sm text-muted-foreground", "{domain}" }
                }
                ShowIcon { name: IconName::ExternalLink, class: "size-5 text-muted-foreground" }
            }
            if let Some((id, sales_id)) = ad.shop_id.clone().map(|id| (id.clone(), id)) {
                Link { to: Route::ShopDetail { id }, class: "flex items-center gap-4 rounded-lg bg-muted p-4 text-base font-semibold text-foreground hover:bg-muted/70",
                    span { class: "flex-1", "See the shop and its products" }
                    ShowIcon { name: IconName::ChevronRight, class: "size-5 text-muted-foreground" }
                }
                ShowSalesButton { shop_id: sales_id, class: SECOND }
            }
        }
    }
}
