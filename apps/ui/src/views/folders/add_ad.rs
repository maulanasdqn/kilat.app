use dioxus::prelude::*;

use crate::api::added_calls::read_ad_link;
use crate::api::added_calls::AddedAd;
use crate::browser::move_to_title;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::folders::screenshot::ShowScreenshotButton;
use crate::views::list_query::ListQuery;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

pub const FIELD: &str = "h-14 w-full rounded-lg border border-foreground/40 bg-transparent px-4 \
    text-base text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary";
pub const LABEL: &str = "text-base font-semibold leading-6 text-foreground";
pub const HELP: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const CARD: &str = "flex min-h-26 items-center gap-4 rounded-lg bg-muted p-4 hover:bg-muted/70";
const LINK_FIELD: &str = "ad-link";
const PICTURE_FIELD: &str = "ad-picture";
const ADD_PICTURE: &str = "Add a screenshot";
const LOADS: &str = "Your screenshot loads…";

fn open_added(added: AddedAd) {
    navigator().replace(Route::AddedAd { id: added.ad.id });
}

#[component]
pub fn ShowAddAd(list: ListQuery) -> Element {
    let link = use_signal(|| list.search.clone());
    let is_unread = use_signal(|| false);
    let links = use_attempt();
    let pictures = use_attempt();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-7",
            ShowBackLink { to: Route::Folders {}, label: "Saved" }
            if is_unread() {
                ShowUnreadLink { link, is_unread, links, pictures }
            } else {
                ShowFirstChoice { link, is_unread, links, pictures }
            }
        }
    }
}

fn start_reading((link, mut is_unread): (Signal<String>, Signal<bool>), links: Attempt) {
    let text = link.peek().trim().to_string();
    links.start(async move {
        if text.is_empty() {
            return Err(Problem::build("Paste the link of the ad first", ""));
        }
        match read_ad_link(&text).await {
            Ok(added) => open_added(added),
            Err(error) if error.is_invalid() => {
                is_unread.set(true);
                move_to_title();
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    });
}

#[component]
fn ShowFirstChoice(
    link: Signal<String>,
    is_unread: Signal<bool>,
    links: Attempt,
    pictures: Attempt,
) -> Element {
    let is_reading = links.is_running();
    let title = if pictures.is_running() {
        LOADS
    } else {
        ADD_PICTURE
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "Add an ad you saw" }
            p { class: "text-base leading-6 text-muted-foreground", "Only your team sees it" }
        }
        div { class: "flex flex-col gap-3",
            ShowScreenshotButton { id: PICTURE_FIELD, class: CARD, label: ADD_PICTURE, attempt: pictures, on_add: open_added,
                span { class: "grid size-12 shrink-0 place-items-center rounded-lg bg-background text-foreground",
                    ShowIcon { name: IconName::Image, class: "size-5" }
                }
                span { class: "flex flex-col",
                    span { class: "text-lg font-bold leading-7 text-foreground", "{title}" }
                    span { class: HELP, "For an ad on Instagram, TikTok or a website" }
                }
            }
            ShowProblemBox { attempt: pictures }
        }
        ShowLinkField { link, is_unread, links, label: "Or paste its link", help: "From the Meta Ad Library or the Google Ads Transparency Center" }
        ShowActionBar { class: "mt-auto gap-3",
            ShowMainPart {
                ShowProblemBox { attempt: links }
                button { r#type: "button", class: MAIN, disabled: is_reading, onclick: move |_| start_reading((link, is_unread), links),
                    if is_reading { "Looking for the ad…" } else { "Find the ad" }
                }
            }
        }
    }
}

#[component]
fn ShowUnreadLink(
    link: Signal<String>,
    is_unread: Signal<bool>,
    links: Attempt,
    pictures: Attempt,
) -> Element {
    let is_reading = links.is_running();
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "kilat cannot read this link" }
            p { class: "text-base leading-6 text-muted-foreground", "Take a screenshot of the ad, and add it here. That works for each ad" }
        }
        ShowLinkField { link, is_unread, links, label: "Your link", help: "kilat reads links from the Meta Ad Library and the Google Ads Transparency Center" }
        ShowActionBar { class: "mt-auto gap-3",
            ShowMainPart {
                ShowProblemBox { attempt: pictures }
                ShowProblemBox { attempt: links }
                ShowScreenshotButton { id: PICTURE_FIELD, class: MAIN, label: ADD_PICTURE, attempt: pictures, on_add: open_added,
                    if pictures.is_running() { "{LOADS}" } else { "{ADD_PICTURE}" }
                }
            }
            button { r#type: "button", class: SECOND, disabled: is_reading, onclick: move |_| start_reading((link, is_unread), links),
                if is_reading { "Looking for the ad…" } else { "Try the link again" }
            }
        }
    }
}

#[component]
fn ShowLinkField(
    link: Signal<String>,
    is_unread: Signal<bool>,
    links: Attempt,
    label: &'static str,
    help: &'static str,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: LINK_FIELD, class: LABEL, "{label}" }
            input { id: LINK_FIELD, aria_describedby: "ad-link-help", class: FIELD, r#type: "url", inputmode: "url", autocapitalize: "none", autocomplete: "off", maxlength: 2000, placeholder: "https://", value: "{link}",
                onkeydown: move |event| if event.key() == Key::Enter { event.prevent_default(); start_reading((link, is_unread), links); },
                oninput: move |event| link.set(event.value())
            }
            p { id: "ad-link-help", class: HELP, "{help}" }
        }
    }
}
