use dioxus::prelude::*;

use crate::api::media::build_small_source;
use crate::api::media::find_image_source;
use crate::api::post_types::PostRequest;
use crate::picture_file::save_picture_file;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const PICTURE_FIELD: &str = "own-picture";
pub const PICTURE_TYPES: &str = "image/jpeg,image/png,image/webp";
pub const LOADS: &str = "Your picture loads…";
const TILE: &str = "h-24 w-20 shrink-0 overflow-hidden rounded-lg";

pub fn list_shown_pictures(pictures: &[String], added: &[String]) -> Vec<String> {
    let mut shown: Vec<String> = Vec::new();
    for key in added.iter().chain(pictures) {
        if !shown.contains(key) {
            shown.push(key.clone());
        }
    }
    shown
}

pub fn use_picture_save(
    on_add: EventHandler<String>,
) -> (
    ReadSignal<bool>,
    ReadSignal<String>,
    EventHandler<FormEvent>,
) {
    let mut problem = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let save = use_callback(move |_: FormEvent| {
        spawn(async move {
            is_saving.set(true);
            problem.set(String::new());
            match save_picture_file(PICTURE_FIELD).await {
                Ok(key) => on_add.call(key),
                Err(error) => problem.set(error),
            }
            is_saving.set(false);
        });
    });
    (is_saving.into(), problem.into(), save)
}

#[component]
pub fn ShowAddTile(
    class: &'static str,
    tile: String,
    on_add: EventHandler<String>,
    #[props(default)] detail: Option<&'static str>,
    children: Element,
) -> Element {
    let (is_saving, problem, save) = use_picture_save(on_add);
    let label = if is_saving() { LOADS } else { "Add" };
    let spoken = if is_saving() { label } else { "Add a picture" };
    rsx! {
        div { class,
            label { class: "relative {tile} cursor-pointer items-center justify-center border border-foreground/40 text-center text-base font-semibold text-foreground focus-within:ring-2 focus-within:ring-ring hover:bg-muted",
                if !is_saving() {
                    ShowIcon { name: IconName::Plus }
                }
                span { aria_hidden: true, "{label}" }
                input { id: PICTURE_FIELD, class: "sr-only", r#type: "file", aria_label: spoken, accept: PICTURE_TYPES, disabled: is_saving(), onchange: save }
            }
            {children}
        }
        if !problem().is_empty() {
            p { role: "alert", class: "text-[0.9375rem] leading-6 text-destructive", "{problem}" }
        } else if let Some(detail) = detail {
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
        }
    }
}

#[component]
pub fn ShowOwnPictures(pictures: Vec<String>, draft: Signal<PostRequest>) -> Element {
    let mut added = use_signal(|| Vec::from_iter(draft.peek().image_key.clone()));
    let shown = list_shown_pictures(&pictures, &added.read());
    let chosen = draft.read().image_key.clone();
    let chosen = chosen.or_else(|| shown.first().cloned());
    let add = move |key: String| {
        added.write().insert(0, key.clone());
        draft.write().image_key = Some(key);
    };
    rsx! {
        ShowAddTile { class: "flex flex-wrap gap-3", tile: "{TILE} flex flex-col gap-1", on_add: add, detail: "We keep your pictures for the next post",
            for (position, key) in shown.into_iter().enumerate() {
                ShowPictureTile { key: "{key}", image_key: key.clone(), position: position + 1, is_chosen: chosen.as_ref() == Some(&key), on_choice: move |key| draft.write().image_key = Some(key) }
            }
        }
    }
}

#[component]
fn ShowPictureTile(
    image_key: String,
    position: usize,
    is_chosen: bool,
    on_choice: EventHandler<String>,
) -> Element {
    let source = find_image_source(Some(&image_key), None);
    let source = source.map(build_small_source).unwrap_or_default();
    let look = if is_chosen {
        "border-2 border-primary"
    } else {
        "border border-border"
    };
    rsx! {
        button { r#type: "button", class: "{TILE} {look} cursor-pointer bg-muted outline-none focus-visible:ring-2 focus-visible:ring-ring", aria_label: "Picture {position}", aria_pressed: is_chosen, onclick: move |_| on_choice.call(image_key.clone()),
            img { class: "size-full object-cover", src: "{source}", alt: "" }
        }
    }
}
