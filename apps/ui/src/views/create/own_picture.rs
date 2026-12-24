use dioxus::prelude::*;

use crate::api::media::find_image_source;
use crate::api::post_types::PostRequest;
use crate::browser::save_picture_file;
use crate::views::account::fields::FIELD;

const FILE_ID: &str = "own-picture";

#[component]
pub fn ShowOwnPicture(draft: Signal<PostRequest>) -> Element {
    let mut problem = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let image = find_image_source(draft.read().image_key.as_deref(), None);
    let text = draft.read().product_text.clone().unwrap_or_default();
    let save = move |_| async move {
        is_saving.set(true);
        problem.set(String::new());
        match save_picture_file(FILE_ID).await {
            Ok(key) => draft.write().image_key = Some(key),
            Err(error) => problem.set(error),
        }
        is_saving.set(false);
    };
    let label = match (is_saving(), image.is_some()) {
        (true, _) => "Your picture loads…",
        (false, true) => "Change the picture",
        (false, false) => "Add a picture",
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            if let Some(image) = image {
                img { class: "max-h-64 w-full rounded-lg bg-background object-contain", src: "{image}", alt: "Your picture" }
            }
            label { class: "grid h-12 cursor-pointer place-items-center rounded-lg border border-foreground/40 text-base font-semibold text-foreground focus-within:ring-2 focus-within:ring-ring hover:bg-background",
                "{label}"
                input { id: FILE_ID, class: "sr-only", r#type: "file", accept: "image/jpeg,image/png,image/webp", disabled: is_saving(), onchange: save }
            }
            if !problem().is_empty() {
                p { role: "alert", class: "text-[0.9375rem] leading-6 text-destructive", "{problem}" }
            }
            div { class: "space-y-2",
                label { r#for: "product-text", class: "block text-sm font-semibold text-foreground", "What is it? One sentence is enough" }
                input { id: "product-text", class: FIELD, r#type: "text", maxlength: 300, value: "{text}",
                    oninput: move |event| draft.write().product_text = Some(event.value()) }
            }
        }
    }
}
