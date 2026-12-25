use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::plan_types::PostPlace;
use crate::api::session::use_api;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::publish::places::set_place;
use crate::views::publish::review_words::PlanChoice;
use crate::views::publish::time_sheet::ShowTimeForm;

const TITLE: &str = "Where and when";

fn get_place_look(is_chosen: bool) -> &'static str {
    if is_chosen {
        "border-primary bg-primary text-primary-foreground"
    } else {
        "border-foreground/40 text-foreground hover:bg-muted"
    }
}

#[component]
pub fn ShowChoiceSheet(choice: Signal<PlanChoice>, on_close: EventHandler<()>) -> Element {
    let mut places = use_signal(|| choice.peek().places.clone());
    let time = use_hook(|| choice.peek().time.clone());
    let blog = use_api(load_blog);
    let has_blog = matches!(&*blog.read(), Some(Ok(site)) if site.can_post());
    let is_empty = places.read().is_empty();
    let save = use_callback(move |moment: (String, String)| {
        let moved = choice.peek().build_moved(places(), moment);
        choice.set(moved);
        on_close.call(());
    });
    rsx! {
        ShowSheet { label: TITLE, on_close,
            ShowSheetHead { title: TITLE, on_close }
            div { class: "flex flex-wrap gap-2", role: "group", aria_label: "Places",
                for place in PostPlace::list_open(has_blog, &places.read()) {
                    button { key: "{place.get_name()}", r#type: "button", class: "h-12 cursor-pointer rounded-full border px-5 text-base font-semibold {get_place_look(places.read().contains(&place))}",
                        aria_pressed: places.read().contains(&place),
                        onclick: move |_| set_place(&mut places.write(), place),
                        "{place.get_name()}"
                    }
                }
            }
            if is_empty {
                p { role: "status", class: "text-[0.9375rem] leading-6 text-warning", "Choose where to post" }
            }
            ShowTimeForm { time, is_running: is_empty, on_save: save }
        }
    }
}
