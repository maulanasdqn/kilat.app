use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SiteRequest;
use crate::api::brand_types::ToldRequest;
use crate::api::client::send_json;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::landing::ShopAddress;
use crate::views::setup::site_watch::wait_for_site;
use crate::views::setup::state::take_wanted_start;
use crate::views::setup::state::use_setup;
use crate::views::setup::state::Setup;
use crate::views::setup::state::ShowPauseLink;

#[component]
pub fn ShowStartPage() -> Element {
    let wanted = use_hook(take_wanted_start);
    let has_website = use_signal(|| wanted != ShopAddress::Social);
    let shop = match wanted {
        ShopAddress::Website(shop) => Some(shop),
        _ => None,
    };
    rsx! {
        if has_website() {
            ShowWebsiteForm { has_website, shop }
        } else {
            ShowToldForm { has_website }
        }
    }
}

async fn read_shop(setup: Setup, address: Signal<String>) -> Result<(), Problem> {
    let body = SiteRequest { address: address() };
    let brand = send_json::<_, Brand>("/brand/site", &body).await?;
    setup.open(brand);
    wait_for_site(setup).await
}

#[component]
fn ShowWebsiteForm(has_website: Signal<bool>, shop: Option<String>) -> Element {
    let setup = use_setup();
    let attempt = use_attempt();
    let mut address = use_signal(|| setup.find_site_address());
    use_hook(move || {
        if setup.has_site_read() {
            return attempt.start(wait_for_site(setup));
        }
        if let Some(shop) = shop {
            address.set(shop);
            attempt.start(read_shop(setup, address));
        }
    });
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(read_shop(setup, address));
    };
    rsx! {
        form { onsubmit: start,
            ShowAccountFrame {
                title: "Where can we find your shop?",
                detail: "We read it once and fill in your brand. You check it on the next screen.",
                actions: rsx! {
                    ShowSubmitButton { label: if attempt.is_running() { "We read your shop" } else { "Read my shop" }, is_running: attempt.is_running() }
                    if attempt.is_running() {
                        p { class: "text-center text-base text-muted-foreground", role: "status", "This can take 40 seconds" }
                    } else {
                        button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(false), "I have no website" }
                        ShowPauseLink {}
                    }
                },
                ShowProblemBox { attempt }
                ShowTextField { id: "website", label: "Website or shop address", value: address, placeholder: "yourshop.com", input_mode: "url" }
            }
        }
    }
}

#[component]
fn ShowToldForm(has_website: Signal<bool>) -> Element {
    let setup = use_setup();
    let attempt = use_attempt();
    let name = use_signal(String::new);
    let offer = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let body = ToldRequest {
                name: name(),
                offer: offer(),
            };
            let brand = send_json::<_, Brand>("/brand/told", &body).await?;
            setup.open(brand);
            Ok(())
        });
    };
    rsx! {
        form { onsubmit: start,
            ShowAccountFrame {
                title: "Tell us what you sell",
                detail: "One sentence is enough.",
                actions: rsx! {
                    ShowSubmitButton { label: "Continue", is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(true), "I have a website" }
                },
                ShowProblemBox { attempt }
                ShowTextField { id: "told-name", label: "Brand name", value: name }
                ShowTextField { id: "told-offer", label: "What do you sell, and who buys it?", value: offer, placeholder: "Coffee beans for people who brew at home" }
            }
        }
    }
}
