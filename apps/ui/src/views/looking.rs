use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::look_types::WordLook;
use crate::api::look_types::WordRequest;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::views::ads::build_word_route;
use crate::views::country_sheet::ShowCountrySheet;
use crate::views::country_words::join_codes;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::look_rows::ShowFirstAds;
use crate::views::look_rows::ShowSourceRows;
use crate::views::look_rows::ShowWiderWords;
use crate::views::market::use_market;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;

type Look = Signal<Option<Result<WordLook, ApiError>>>;

async fn watch_word(mut look: Look, (word, country): (String, String)) {
    let query = encode_query_value(&word);
    let path = format!("/searches?word={query}&country={country}");
    let body = WordRequest { word, country };
    look.set(Some(send_json("/searches", &body).await));
    loop {
        let pause = match &*look.peek() {
            Some(Ok(found)) => found.find_pause(),
            _ => None,
        };
        let Some(pause) = pause else {
            return;
        };
        wait_for_millis(pause).await;
        if let Ok(found) = fetch_json::<WordLook>(&path).await {
            look.set(Some(Ok(found)));
        }
    }
}

#[component]
pub fn ShowLooking(word: String, country: String) -> Element {
    rsx! {
        ShowWordLook { key: "{word}-{country}", word, country }
    }
}

#[component]
fn ShowWordLook(word: String, country: String) -> Element {
    let look: Look = use_signal(|| None);
    use_hook(move || spawn(watch_word(look, (word, country))));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            ShowBackLink { to: Route::Ads { list: ListQuery::default() }, label: "Ads" }
            match look() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(found)) => rsx! { ShowLookBody { look: found } },
            }
        }
    }
}

#[component]
fn ShowLookBody(look: WordLook) -> Element {
    let to = build_word_route(&look.word, &look.join_codes());
    let count = format_noun_count(look.ad_count, "ad");
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-[1.75rem] font-bold leading-[2.125rem] tracking-tight text-foreground [overflow-wrap:anywhere]", "{look.format_title()}" }
            p { class: "text-base leading-relaxed text-muted-foreground", "{look.format_detail()}" }
        }
        if look.is_empty() {
            ShowWiderWords { look: look.clone() }
            ShowOtherCountry { look }
        } else {
            ShowSourceRows { sources: look.sources.clone() }
            ShowFirstAds { look: look.clone() }
            if look.ad_count > 0 {
                Link { to, class: "sticky bottom-4 flex h-14 items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "See the {count}" }
            }
        }
    }
}

#[component]
fn ShowOtherCountry(look: WordLook) -> Element {
    let market = use_market();
    let navigator = use_navigator();
    let mut is_open = use_signal(|| false);
    let start = move |_| {
        is_open.set(false);
        let chosen = market.list_chosen();
        if chosen
            .iter()
            .any(|country| !look.countries.contains(country))
        {
            let (word, country) = (look.word.clone(), join_codes(&chosen));
            navigator.replace(Route::Looking { word, country });
        }
    };
    rsx! {
        ShowButton { class: "h-14 w-full text-base", variant: ButtonVariant::Outline, onclick: move |_| is_open.set(true), "Look in another country" }
        if is_open() {
            ShowCountrySheet { on_close: move |()| is_open.set(false), on_save: start }
        }
    }
}

#[component]
pub fn ShowLookStart(
    controls: ListControls,
    is_country_open: Signal<bool>,
    #[props(default)] is_main: bool,
) -> Element {
    let word = (controls.search)().trim().to_string();
    let chosen = use_market().list_chosen();
    if word.is_empty() {
        return rsx! { ShowLastLooks {} };
    }
    let label = "Look for new ads with these words";
    let color = if is_main {
        "bg-primary text-primary-foreground hover:bg-primary/85"
    } else {
        "border border-foreground/40 text-foreground hover:bg-muted"
    };
    let look = format!("flex min-h-14 w-full cursor-pointer items-center justify-center rounded-lg px-4 text-base font-semibold {color}");
    rsx! {
        if chosen.is_empty() {
            button { class: look, onclick: move |_| is_country_open.set(true), "{label}" }
        } else {
            Link { to: Route::Looking { word, country: join_codes(&chosen) }, class: look, "{label}" }
        }
    }
}

#[component]
fn ShowLastLooks() -> Element {
    let looks = use_api(|| fetch_json::<Vec<WordLook>>("/searches/recent"));
    let Some(Ok(looks)) = looks.read().clone() else {
        return rsx! {};
    };
    if looks.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col rounded-lg bg-muted px-4 py-3",
            h2 { class: "text-base text-muted-foreground", "Your last searches" }
            div { class: "divide-y divide-border",
                for look in looks {
                    Link { key: "{look.word}-{look.join_codes()}", to: Route::Looking { word: look.word.clone(), country: look.join_codes() }, class: "flex min-h-12 items-center justify-between gap-3 text-base hover:underline",
                        span { class: "min-w-0 truncate font-semibold text-foreground", "{look.word}" }
                        span { class: "shrink-0 text-muted-foreground", "{look.format_short_state()}" }
                    }
                }
            }
        }
    }
}
