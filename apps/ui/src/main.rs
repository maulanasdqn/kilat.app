#![allow(non_snake_case)]

mod api;
mod browser;
mod layout;
mod route;
mod sample;
mod ui;
mod views;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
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
