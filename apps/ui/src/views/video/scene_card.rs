use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::media::build_small_source;
use crate::api::video_types::Scene;
use crate::picture_file::save_picture_file;
use crate::ui::toast::use_toasts;
use crate::views::create::AREA;
use crate::views::text_language::find_text_language;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_words::format_scene_line;
use crate::views::video::scene_words::SceneMove;

const ACTION: &str = "h-11 cursor-pointer px-2 text-[0.9375rem] font-semibold \
    hover:underline disabled:cursor-not-allowed disabled:opacity-60 disabled:no-underline";
const MAX_WORDS: usize = 160;

#[component]
fn ShowScenePicture(scene: Scene, class: &'static str) -> Element {
    let image = scene.image_source().map(build_small_source);
    rsx! {
        div { class: "shrink-0 overflow-hidden rounded-lg bg-background {class}",
            if let Some(image) = image {
                img { class: "size-full object-cover", src: "{image}", alt: "" }
            }
        }
    }
}

#[component]
pub fn ShowSceneCard(scene: Scene, place: usize, editor: SceneEditor) -> Element {
    let mut open = editor.open;
    if open() == Some(place) {
        return rsx! { ShowOpenScene { scene, place, editor } };
    }
    let lang = find_text_language(&scene.words);
    rsx! {
        button { r#type: "button", class: "flex w-full cursor-pointer items-center gap-4 rounded-lg bg-muted p-3 text-left hover:bg-muted/70", onclick: move |_| open.set(Some(place)),
            ShowScenePicture { scene: scene.clone(), class: "h-21 w-14" }
            span { class: "flex min-w-0 flex-1 flex-col gap-1",
                span { class: "break-words text-[1.0625rem] font-semibold leading-6 text-foreground", lang, "{scene.words}" }
                span { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_scene_line(&scene)}" }
            }
        }
    }
}

#[component]
fn ShowOpenScene(scene: Scene, place: usize, editor: SceneEditor) -> Element {
    let count = editor.scenes.read().len();
    let field = format!("scene-words-{place}");
    let toasts = use_toasts();
    rsx! {
        section { class: "flex w-full flex-col gap-4 rounded-lg border-2 border-foreground bg-muted p-4", aria_label: "Scene {place + 1}",
            div { class: "flex w-full items-start gap-4",
                ShowScenePicture { scene: scene.clone(), class: "h-33 w-22" }
                div { class: "flex min-w-0 flex-1 flex-col gap-2",
                    label { r#for: "{field}", class: "text-sm font-semibold text-foreground", "On the screen" }
                    textarea { id: "{field}", class: AREA, maxlength: MAX_WORDS, value: "{scene.words}",
                        oninput: move |event| editor.set_words(place, event.value()),
                        onchange: move |_| editor.save() }
                }
            }
            ShowPictureButton { place, has_picture: scene.image_key.is_some(), editor }
            div { class: "-mx-2 flex flex-wrap items-center justify-between",
                button { r#type: "button", class: ACTION, disabled: place == 0, onclick: move |_| editor.move_to(place, SceneMove::Up), "Move up" }
                button { r#type: "button", class: ACTION, disabled: place + 1 == count, onclick: move |_| editor.move_to(place, SceneMove::Down), "Move down" }
                ShowLongPress { label: "Delete", class: "{ACTION} text-destructive rounded-md px-3", disabled: count == 1, on_done: move |()| editor.delete(place, toasts) }
                button { r#type: "button", class: ACTION, onclick: move |_| editor.close(place), "Done" }
            }
        }
    }
}

#[component]
fn ShowPictureButton(place: usize, has_picture: bool, editor: SceneEditor) -> Element {
    let field = format!("scene-picture-{place}");
    let mut problem = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let id = field.clone();
    let save = move |_| {
        let id = id.clone();
        async move {
            is_saving.set(true);
            problem.set(String::new());
            match save_picture_file(&id).await {
                Ok(image_key) => editor.set_picture(place, &image_key),
                Err(error) => problem.set(error),
            }
            is_saving.set(false);
        }
    };
    let label = match (is_saving(), has_picture) {
        (true, _) => "Your photo loads…",
        (false, true) => "Use a different photo",
        (false, false) => "Add a photo",
    };
    rsx! {
        label { class: "relative grid h-12 cursor-pointer place-items-center rounded-lg border border-foreground/40 text-base font-semibold text-foreground focus-within:ring-2 focus-within:ring-ring hover:bg-background",
            "{label}"
            input { id: "{field}", class: "sr-only", r#type: "file", accept: "image/jpeg,image/png,image/webp", disabled: is_saving(), onchange: save }
        }
        if !problem().is_empty() {
            p { role: "alert", class: "text-[0.9375rem] leading-6 text-destructive", "{problem}" }
        }
    }
}
