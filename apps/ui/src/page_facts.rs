use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;

const ICON: Asset = asset!("/pictures/icon.svg");
const TOUCH_ICON: Asset = asset!("/pictures/icon.png");
const PREVIEW: Asset = asset!("/pictures/preview.jpg");
const PREVIEW_TITLE: &str = "See the ads that last";
const DESCRIPTION: &str =
    "kilat shows the ads that run in your market, and how long each one runs. \
    Save the good ones and follow the shops you want to beat.";

#[component]
pub fn ShowPageFacts() -> Element {
    let site_url = use_public_settings().site_url;
    let site_url = site_url.trim_end_matches('/');
    rsx! {
        document::Link { rel: "icon", r#type: "image/svg+xml", href: ICON }
        document::Link { rel: "apple-touch-icon", href: TOUCH_ICON }
        document::Link { rel: "manifest", href: "/app.webmanifest" }
        document::Meta { name: "theme-color", content: "#0a0a0a" }
        document::Meta { name: "description", content: DESCRIPTION }
        document::Meta { property: "og:site_name", content: "kilat" }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:title", content: PREVIEW_TITLE }
        document::Meta { property: "og:description", content: DESCRIPTION }
        document::Meta { property: "og:image", content: "{site_url}{PREVIEW}" }
        document::Meta { property: "og:image:width", content: "1200" }
        document::Meta { property: "og:image:height", content: "630" }
        document::Meta { name: "twitter:card", content: "summary_large_image" }
    }
}
