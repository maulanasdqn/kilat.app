#![allow(non_snake_case)]

mod api;
mod browser;
mod browser_time;
mod clock;
mod layout;
mod route;
mod ui;
mod views;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(ShowApp);
}

#[component]
fn ShowApp() -> Element {
    rsx! {
        document::Title { "kilat.app" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap",
        }
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/tailwind.css"),
        }
        Router::<route::Route> {}
    }
}
