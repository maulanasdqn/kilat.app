use dioxus::prelude::*;

use crate::api::added_calls::AddedAd;
use crate::api::media::build_small_source;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::folders::added_ad::LOADS;
use crate::views::folders::added_ad::PICTURE_FIELD;
use crate::views::folders::screenshot::ShowScreenshotButton;

const THUMB: &str = "grid size-16 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted \
    text-muted-foreground";
const TEXT_BUTTON: &str = "inline-flex min-h-11 items-center rounded-md text-base font-semibold \
    text-foreground hover:underline";

#[component]
pub fn ShowLargePicture(picture: Signal<Option<String>>) -> Element {
    rsx! {
        if let Some(source) = picture() {
            img { class: "sticky top-8 hidden max-h-[calc(100dvh-8.5rem)] w-full rounded-lg bg-muted object-contain lg:block", src: "{source}", alt: "The ad that you add" }
        }
    }
}

#[component]
pub fn ShowFormPicture(
    id: String,
    is_own: bool,
    picture: Signal<Option<String>>,
    pictures: Attempt,
) -> Element {
    let mut is_changed = use_signal(|| is_own);
    let name = if is_changed() {
        "Your screenshot"
    } else {
        "Picture of the ad"
    };
    let (line, action) = match picture() {
        _ if pictures.is_running() => (LOADS, "Change"),
        None => ("This ad has no picture", "Add"),
        Some(_) => (name, "Change"),
    };
    let spoken = match action {
        "Add" => "Add a picture",
        _ => "Change the picture",
    };
    let set_picture = move |added: AddedAd| {
        picture.set(added.ad.image_source());
        is_changed.set(true);
    };
    rsx! {
        div { class: "flex items-center gap-4",
            ShowThumb { source: picture(), name }
            p { role: "status", class: "min-w-0 flex-1 text-base leading-6 text-foreground", "{line}" }
            ShowScreenshotButton { id: PICTURE_FIELD, class: TEXT_BUTTON, label: spoken, ad_id: id, attempt: pictures, on_add: set_picture, "{action}" }
        }
        ShowProblemBox { attempt: pictures }
    }
}

#[component]
fn ShowThumb(source: Option<String>, name: &'static str) -> Element {
    let mut is_open = use_signal(|| false);
    let Some(source) = source else {
        return rsx! {
            div { class: THUMB, ShowIcon { name: IconName::Image, class: "size-5" } }
        };
    };
    let small = build_small_source(source.clone());
    rsx! {
        button { r#type: "button", class: "{THUMB} cursor-pointer lg:hidden", aria_label: "Open the picture", onclick: move |_| is_open.set(true),
            img { class: "size-full object-cover", src: "{small}", alt: "" }
        }
        if is_open() {
            ShowSheet { label: name, place: SheetPlace::Full, on_close: move |()| is_open.set(false),
                ShowSheetHead { title: name, on_close: move |()| is_open.set(false) }
                img { class: "w-full rounded-lg bg-muted", src: "{source}", alt: "The ad that you add" }
            }
        }
    }
}
