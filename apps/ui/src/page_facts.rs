use dioxus::prelude::*;

use crate::api::early::{use_early_answers, EarlyAnswers};
use crate::api::public_settings::use_public_settings;
use crate::api::shared_types::{SharedBoard, SharedItem};

const ICON: Asset = asset!("/pictures/icon.svg");
const TOUCH_ICON: Asset = asset!("/pictures/icon.png");
const PREVIEW: Asset = asset!("/pictures/preview.jpg");
const PREVIEW_TITLE: &str = "See the ads that last";
const BOARD_START: &str = "/shared/";
const DESCRIPTION: &str =
    "kilat shows the ads that run in your market, and how long each one runs. \
    Save the good ones and follow the shops you want to beat.";

#[derive(Clone, Debug, PartialEq)]
pub struct LinkPreview {
    pub title: String,
    pub image: String,
    pub is_general: bool,
}

fn build_board_title(board: &SharedBoard) -> String {
    let name = board.name.trim();
    let brand = board.brand_name.trim();
    if brand.is_empty() {
        return format!("{name}, a board on kilat");
    }
    format!("{name}, a board from {brand}")
}

fn build_full_url(site_url: &str, source: String) -> String {
    if source.starts_with('/') {
        return format!("{site_url}{source}");
    }
    source
}

pub fn build_link_preview(answers: &EarlyAnswers, site_url: &str) -> LinkPreview {
    let general = LinkPreview {
        title: PREVIEW_TITLE.to_string(),
        image: format!("{site_url}{PREVIEW}"),
        is_general: true,
    };
    let Some(board) = answers.find_start::<SharedBoard>(BOARD_START) else {
        return general;
    };
    let picture = board.items.iter().find_map(SharedItem::image_source);
    LinkPreview {
        title: build_board_title(&board),
        image: picture.map_or(general.image, |source| build_full_url(site_url, source)),
        is_general: false,
    }
}

#[component]
pub fn ShowPageFacts() -> Element {
    let site_url = use_public_settings().site_url;
    let site_url = site_url.trim_end_matches('/');
    let preview = build_link_preview(&use_early_answers(), site_url);
    rsx! {
        document::Link { rel: "icon", r#type: "image/svg+xml", href: ICON }
        document::Link { rel: "apple-touch-icon", href: TOUCH_ICON }
        document::Link { rel: "manifest", href: "/app.webmanifest" }
        document::Meta { name: "description", content: DESCRIPTION }
        document::Meta { property: "og:site_name", content: "kilat" }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { property: "og:title", content: preview.title }
        document::Meta { property: "og:description", content: DESCRIPTION }
        document::Meta { property: "og:image", content: preview.image }
        if preview.is_general {
            document::Meta { property: "og:image:width", content: "1200" }
            document::Meta { property: "og:image:height", content: "630" }
        }
        document::Meta { name: "twitter:card", content: "summary_large_image" }
    }
}

#[cfg(test)]
#[path = "page_facts_tests.rs"]
mod tests;
