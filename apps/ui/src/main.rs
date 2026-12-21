#![allow(non_snake_case)]

mod api;
mod layout;
mod route;
mod ui;
mod views;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/tailwind.css"),
        }
        Router::<route::Route> {}
    }
}
