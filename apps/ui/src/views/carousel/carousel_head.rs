use dioxus::prelude::*;

use crate::views::carousel::carousel_page::LINE_TEXT;
use crate::views::carousel::carousel_page::TITLE;
use crate::views::create::ShowSourceAd;
use crate::views::publish::ShowDeviceWords;
#[component]
pub fn ShowCarouselHead(line: Option<String>, ad_id: Option<String>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "Your carousel" }
            if let Some(line) = line {
                p { class: LINE_TEXT, ShowDeviceWords { text: line } }
            }
            ShowSourceAd { ad_id }
        }
    }
}
