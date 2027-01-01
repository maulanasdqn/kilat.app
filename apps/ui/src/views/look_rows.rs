use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::look_types::SearchState;
use crate::api::look_types::SourceLook;
use crate::api::look_types::WordLook;
use crate::api::types::Page;
use crate::browser_time::load_local_time;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_small_image;
use crate::views::ads::build_word_route;
use crate::views::format::format_noun_count;
use crate::views::look_words::format_first_letter;
use crate::views::look_words::format_run;
use crate::views::look_words::format_source_name;
use crate::views::look_words::format_source_state;
use crate::views::paged_list::encode_query_value;
use crate::views::text_language::find_ad_language;

const FIRST_ADS: usize = 3;
const TITLE: &str = "border-b border-border pb-3 text-lg font-bold leading-7 text-foreground";

#[component]
pub fn ShowSourceRows(sources: Vec<SourceLook>) -> Element {
    rsx! {
        div { class: "divide-y divide-border rounded-lg bg-muted px-4", role: "status",
            for look in sources {
                ShowSourceRow { key: "{look.source}", look }
            }
        }
    }
}

#[component]
fn ShowSourceRow(look: ReadSignal<SourceLook>) -> Element {
    let next_time = use_resource(move || {
        let next = look().next_try_at;
        async move { load_local_time(&next?).await }
    });
    let look = look();
    let time = next_time.read().clone().flatten();
    let has_ads = look.ad_count > 0 && look.state != SearchState::Waiting;
    let color = if has_ads {
        "font-semibold text-brand"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        div { class: "flex min-h-14 items-center justify-between gap-3 py-3 text-base",
            span { class: "font-medium text-foreground", "{format_source_name(&look.source)}" }
            span { class: "shrink-0 {color}", "{format_source_state(&look, time.as_deref())}" }
        }
    }
}

#[component]
pub fn ShowFirstAds(look: ReadSignal<WordLook>) -> Element {
    let topic = use_memo(move || {
        let look = look();
        (look.word.clone(), look.join_codes(), look.ad_count)
    });
    let ads = use_resource(move || {
        let (word, country, ad_count) = topic();
        let word = encode_query_value(&word);
        let place = format!("country={country}&sort=running&per_page={FIRST_ADS}");
        let path = (ad_count > 0).then(|| format!("/ads?q={word}&{place}"));
        async move { fetch_json::<Page<Ad>>(&path?).await.ok() }
    });
    let rows = ads.read().clone().flatten().map(|page| page.data);
    let Some(rows) = rows.filter(|rows| !rows.is_empty()) else {
        return rsx! {};
    };
    let title = if look.read().is_running() {
        "The first ones are here"
    } else {
        "The longest running ones"
    };
    rsx! {
        section { class: "flex flex-col",
            h2 { class: TITLE, "{title}" }
            div { class: "divide-y divide-border",
                for ad in rows {
                    ShowFirstAd { key: "{ad.id}", ad }
                }
            }
        }
    }
}

#[component]
fn ShowFirstAd(ad: Ad) -> Element {
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, class: "flex items-center gap-4 py-4 hover:bg-muted/40",
            div { class: "size-20 shrink-0 overflow-hidden rounded-lg bg-muted",
                if let Some(image) = find_small_image(&ad) {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    div { class: "grid size-full place-items-center text-muted-foreground",
                        ShowIcon { name: IconName::Megaphone, class: "size-6" }
                    }
                }
            }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 text-base font-semibold text-foreground", lang: find_ad_language(&ad), "{ad.title}" }
                p { class: "mt-1 text-[0.9375rem] text-muted-foreground", "{format_run(&ad)}" }
            }
        }
    }
}

#[component]
pub fn ShowWiderWords(look: WordLook) -> Element {
    if look.wider.is_empty() {
        return rsx! {};
    }
    let places = look.join_codes();
    rsx! {
        section { class: "flex flex-col",
            h2 { class: TITLE, "Try a wider word" }
            div { class: "divide-y divide-border",
                for row in look.wider {
                    Link { key: "{row.word}", to: build_word_route(&row.word, &places), class: "flex min-h-14 items-center justify-between gap-3 text-base hover:bg-muted/40",
                        span { class: "font-semibold text-foreground", "{format_first_letter(&row.word)}" }
                        span { class: "shrink-0 text-muted-foreground", "{format_noun_count(row.ad_count, \"ad\")}" }
                    }
                }
            }
        }
    }
}
