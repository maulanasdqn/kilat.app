use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::SiteRequest;
use crate::api::brand_types::ToldRequest;
use crate::api::client::send_json;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ProblemBox;
use crate::views::account::fields::TextField;
use crate::views::account::frame::AccountFrame;
use crate::views::account::frame::SubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::setup::state::use_setup;
use crate::views::setup::state::PauseLink;

#[component]
pub fn StartPage() -> Element {
    let has_website = use_signal(|| true);
    rsx! {
        if has_website() {
            WebsiteForm { has_website }
        } else {
            ToldForm { has_website }
        }
    }
}

#[component]
fn WebsiteForm(has_website: Signal<bool>) -> Element {
    let setup = use_setup();
    let attempt = use_attempt();
    let address = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let body = SiteRequest { address: address() };
            let brand = send_json::<_, Brand>("/brand/site", &body).await?;
            setup.open(brand);
            Ok(())
        });
    };
    rsx! {
        form { onsubmit: start,
            AccountFrame {
                title: "Find ads that fit your brand",
                detail: "Type your website. We read it and pick ads from brands that sell the same things.",
                actions: rsx! {
                    SubmitButton { label: if attempt.is_running() { "We read your website" } else { "Read my website" }, is_running: attempt.is_running() }
                    if attempt.is_running() {
                        p { class: "text-center text-base text-muted-foreground", role: "status", "This can take 40 seconds" }
                    } else {
                        button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(false), "I have no website" }
                        PauseLink {}
                    }
                },
                ProblemBox { attempt }
                TextField { id: "website", label: "Your website", value: address, placeholder: "yourshop.com", input_mode: "url" }
            }
        }
    }
}

#[component]
fn ToldForm(has_website: Signal<bool>) -> Element {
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
            AccountFrame {
                title: "Tell us what you sell",
                detail: "One sentence is enough.",
                actions: rsx! {
                    SubmitButton { label: "Continue", is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| has_website.set(true), "I have a website" }
                },
                ProblemBox { attempt }
                TextField { id: "told-name", label: "Brand name", value: name }
                TextField { id: "told-offer", label: "What do you sell, and who buys it?", value: offer, placeholder: "Coffee beans for people who brew at home" }
            }
        }
    }
}
