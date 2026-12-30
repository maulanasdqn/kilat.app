#![allow(non_snake_case)]

mod api;
mod browser;
mod browser_media;
mod browser_phone;
mod browser_time;
mod clock;
mod font;
mod layout;
mod local_time;
#[cfg(feature = "server")]
mod old_address;
mod page_facts;
#[cfg(feature = "server")]
mod page_files;
mod parts;
mod picture_file;
mod route;
#[cfg(feature = "server")]
mod server_start;
mod ui;
mod views;

use dioxus::prelude::*;

use crate::api::early::install_early_answers;
use crate::api::public_settings::install_public_settings;
use crate::font::ShowFont;
use crate::page_facts::ShowPageFacts;

#[cfg(feature = "server")]
fn main() {
    server_start::start_server(ShowApp);
}

#[cfg(not(feature = "server"))]
fn main() {
    parts::start_app(ShowApp);
}

#[component]
fn ShowApp() -> Element {
    install_public_settings();
    install_early_answers();
    rsx! {
        document::Title { "kilat.app" }
        ShowFont {}
        ShowPageFacts {}
        parts::ShowPartFiles {}
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/tailwind.css"),
        }
        Router::<route::Route> {}
    }
}
