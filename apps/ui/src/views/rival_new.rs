use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::rival_types::RivalPage;
use crate::api::rival_types::RivalShop;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_small_image;
use crate::views::ad_words::format_ad_title;
use crate::views::rival_words::format_drop_title;
use crate::views::rival_words::format_new_title;
use crate::views::rival_words::format_shared_word;

const CARD: &str = "flex flex-col gap-4 rounded-2xl border border-border bg-card p-5";
const LINE: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowNewAds(page: RivalPage) -> Element {
    let can_write = use_session().can_write();
    let new = page.ads.new.clone();
    let first = new.ads.first().map(|ad| ad.id.clone());
    rsx! {
        section { class: CARD,
            div {
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_new_title(&page)}" }
                if let Some(line) = format_shared_word(&new) {
                    p { class: LINE, "{line}" }
                }
            }
            if !new.ads.is_empty() {
                div { class: "grid grid-cols-3 gap-2",
                    for ad in new.ads {
                        ShowNewPicture { key: "{ad.id}", ad }
                    }
                }
            }
            if let Some(id) = first.filter(|_| can_write) {
                Link { to: Route::MakeVersion { id }, class: "flex h-12 w-full items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Make my version" }
            }
        }
    }
}

#[component]
fn ShowNewPicture(ad: Ad) -> Element {
    let mut is_broken = use_signal(|| false);
    let image = find_small_image(&ad).filter(|_| !is_broken());
    let title = format_ad_title(&ad);
    rsx! {
        Link { to: Route::AdPage { id: ad.id.clone() }, aria_label: "{title}", class: "grid h-23 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring",
            if let Some(image) = image {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                span { class: "line-clamp-3 px-2 text-center text-sm leading-5", "{title}" }
            }
        }
    }
}

#[component]
pub fn ShowLowerPrices(shop: RivalShop) -> Element {
    let to = Route::ShopPrices {
        id: shop.id,
        since: shop.since,
    };
    rsx! {
        Link { to, class: "flex min-h-14 items-center justify-between gap-3 rounded-2xl border border-border bg-card p-5 text-base font-semibold leading-6 text-foreground outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring",
            "{format_drop_title(shop.drop_count)}"
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}
