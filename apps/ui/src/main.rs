#![allow(non_snake_case)]

mod api;
mod browser;
mod browser_time;
mod clock;
mod font;
mod layout;
mod page_facts;
mod route;
mod ui;
mod views;

use dioxus::prelude::*;

use crate::font::ShowFont;
use crate::page_facts::ShowPageFacts;

fn main() {
    dioxus::launch(ShowApp);
}

#[component]
fn ShowApp() -> Element {
    rsx! {
        document::Title { "kilat.app" }
        ShowFont {}
        ShowPageFacts {}
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/tailwind.css"),
        }
        Router::<route::Route> {}
    }
}
