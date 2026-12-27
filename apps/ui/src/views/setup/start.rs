use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SiteRequest;
use crate::api::brand_types::ToldRequest;
use crate::api::client::send_json;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::landing::ShopAddress;
use crate::views::own_brands::NewBrand;
use crate::views::own_brands::ShowWayChoice;
use crate::views::setup::second_brand::is_new_name;
use crate::views::setup::second_brand::is_new_site;
use crate::views::setup::second_brand::ShowSecondBrand;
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
fn ShowSiteActions(attempt: Attempt, has_website: Signal<bool>) -> Element {
    rsx! {
        ShowSubmitButton { label: if attempt.is_running() { "We read your site" } else { "Read my site" }, is_running: attempt.is_running() }
        if attempt.is_running() {
            p { class: "text-center text-base text-muted-foreground", role: "status", "This can take 40 seconds" }
        } else {
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(false), "I have no website" }
            ShowPauseLink {}
        }
    }
}

#[component]
fn ShowWebsiteForm(has_website: Signal<bool>, shop: Option<String>) -> Element {
    let setup = use_setup();
    let attempt = use_attempt();
    let mut address = use_signal(|| setup.find_site_address());
    let mut is_asking = use_signal(|| false);
    let mut read = move || {
        let used = setup.find_used_brand();
        if used.is_some_and(|brand| is_new_site(&brand, &address.peek())) {
            return is_asking.set(true);
        }
        attempt.start(read_shop(setup, address));
    };
    use_hook(move || {
        if setup.has_site_read() {
            return attempt.start(wait_for_site(setup));
        }
        if let Some(shop) = shop {
            address.set(shop);
            read();
        }
    });
    let start = move |event: FormEvent| {
        event.prevent_default();
        read();
    };
    if is_asking() {
        return rsx! {
            ShowSecondBrand { wanted: NewBrand::Site(address()), attempt, on_accept: move |()| attempt.start(read_shop(setup, address)), on_back: move |()| is_asking.set(false) }
        };
    }
    rsx! { ShowAddressForm { attempt, has_website, address, on_submit: start } }
}

#[component]
fn ShowAddressForm(
    attempt: Attempt,
    has_website: Signal<bool>,
    address: Signal<String>,
    on_submit: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        form { onsubmit: move |event| on_submit.call(event),
            ShowAccountFrame {
                title: "What is your website?",
                detail: "We read it once and fill in your brand. You check it on the next screen.",
                actions: rsx! { ShowSiteActions { attempt, has_website } },
                ShowProblemBox { attempt }
                ShowTextField { id: "website", label: "Website or shop address", value: address, placeholder: "yourshop.com", input_mode: "url" }
            }
        }
    }
}

async fn save_told(
    setup: Setup,
    (name, offer, way): (Signal<String>, Signal<String>, Signal<String>),
) -> Result<(), Problem> {
    let body = ToldRequest {
        name: name(),
        offer: offer(),
        way_to_buy: way(),
    };
    let brand = send_json::<_, Brand>("/brand/told", &body).await?;
    setup.open(brand);
    Ok(())
}

#[component]
fn ShowToldForm(has_website: Signal<bool>) -> Element {
    let setup = use_setup();
    let attempt = use_attempt();
    let name = use_signal(String::new);
    let offer = use_signal(String::new);
    let way = use_signal(String::new);
    let mut is_asking = use_signal(|| false);
    let send = move || attempt.start(save_told(setup, (name, offer, way)));
    let start = move |event: FormEvent| {
        event.prevent_default();
        let used = setup.find_used_brand();
        if used.is_some_and(|brand| is_new_name(&brand, &name.peek())) {
            return is_asking.set(true);
        }
        send();
    };
    if is_asking() {
        return rsx! {
            ShowSecondBrand { wanted: NewBrand::Told { name: name(), offer: offer(), way: way() }, attempt, on_accept: move |()| send(), on_back: move |()| is_asking.set(false) }
        };
    }
    rsx! {
        form { onsubmit: start,
            ShowAccountFrame {
                title: "Tell us what you sell",
                detail: "Short answers are enough",
                on_back: move |()| has_website.set(true),
                actions: rsx! {
                    ShowSubmitButton { label: "Continue", is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(true), "I have a website" }
                },
                ShowProblemBox { attempt }
                ShowTextField { id: "told-name", label: "Brand name", value: name }
                ShowTextField { id: "told-offer", label: "What do you sell, and who buys it?", value: offer, placeholder: "Coffee beans for people who brew at home" }
                ShowWayChoice { way }
            }
        }
    }
}
