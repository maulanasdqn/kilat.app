use dioxus::prelude::*;

use crate::api::picture_calls::PostPicture;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::create::post_ready::MAIN;
use crate::views::create::site_picture::ShowSiteTile;

const TITLE: &str = "Choose a picture";

#[component]
pub fn ShowSiteSheet(
    rows: Vec<PostPicture>,
    chosen: Option<String>,
    on_choice: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    let mut wanted = use_signal(|| chosen);
    let mut lost = use_signal(Vec::<String>::new);
    let save = move |_| {
        if let Some(key) = wanted() {
            on_choice.call(key);
        }
        on_close.call(());
    };
    let hide = move |key: String| {
        if wanted.peek().as_ref() == Some(&key) {
            wanted.set(None);
        }
        lost.write().push(key);
    };
    let shown = rows
        .into_iter()
        .filter(|row| !lost.read().contains(&row.image_key));
    rsx! {
        ShowSheet { label: TITLE, on_close,
            ShowSheetHead { title: TITLE, on_close }
            div { class: "grid grid-cols-3 gap-3",
                for (place, row) in shown.enumerate() {
                    ShowSiteTile { key: "{row.image_key}", is_chosen: wanted.read().as_ref() == Some(&row.image_key), label: "Picture {place + 1}", row, on_choice: move |key| wanted.set(Some(key)), on_lost: hide }
                }
            }
            div { class: "sticky -bottom-6 -mb-6 bg-background pb-6 pt-2",
                button { r#type: "button", class: "{MAIN} w-full", disabled: wanted.read().is_none(), onclick: save, "Use this picture" }
            }
        }
    }
}
