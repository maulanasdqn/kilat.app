use dioxus::server::axum::http::header::CACHE_CONTROL;
use dioxus::server::axum::http::header::CONTENT_TYPE;
use dioxus::server::axum::routing::get;
use dioxus::server::axum::Router;

const PNG: &str = "image/png";
const ONE_DAY: &str = "public, max-age=86400";
const ALWAYS_NEW: &str = "no-cache";

type PageFile = (&'static str, &'static str, &'static [u8]);

const PICTURES: [PageFile; 4] = [
    ("/icon-192.png", PNG, include_bytes!("icon-192.png")),
    ("/icon-512.png", PNG, include_bytes!("icon-512.png")),
    ("/icon-mask.png", PNG, include_bytes!("icon-mask.png")),
    ("/badge.png", PNG, include_bytes!("badge.png")),
];
const TEXTS: [PageFile; 2] = [
    (
        "/app.webmanifest",
        "application/manifest+json",
        include_bytes!("app.webmanifest"),
    ),
    (
        "/reminders.js",
        "text/javascript; charset=utf-8",
        include_bytes!("reminders.js"),
    ),
];

fn add_file(router: Router, (path, kind, bytes): PageFile, life: &'static str) -> Router {
    let send = move || async move { ([(CONTENT_TYPE, kind), (CACHE_CONTROL, life)], bytes) };
    router.route(path, get(send))
}

pub fn add_page_files(router: Router) -> Router {
    let router = PICTURES
        .into_iter()
        .fold(router, |router, file| add_file(router, file, ONE_DAY));
    TEXTS
        .into_iter()
        .fold(router, |router, file| add_file(router, file, ALWAYS_NEW))
}

#[cfg(test)]
#[path = "page_files_tests.rs"]
mod tests;
