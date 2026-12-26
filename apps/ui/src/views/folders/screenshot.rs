use dioxus::prelude::*;

use crate::api::added_calls::AddedAd;
use crate::picture_file::send_picture_file;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::create::PICTURE_TYPES;

#[component]
pub fn ShowScreenshotButton(
    id: &'static str,
    class: String,
    label: &'static str,
    attempt: Attempt,
    on_add: EventHandler<AddedAd>,
    #[props(default)] ad_id: Option<String>,
    children: Element,
) -> Element {
    let is_running = attempt.is_running();
    let start = move |_: FormEvent| {
        let ad_id = ad_id.clone();
        attempt.start(async move {
            let (method, path) = match ad_id {
                Some(ad_id) => ("PUT", format!("/ads/added/{ad_id}/picture")),
                None => ("POST", "/ads/added/pictures".to_string()),
            };
            let added = send_picture_file::<AddedAd>(id, (method, &path)).await;
            on_add.call(added.map_err(|text| Problem::build(text, ""))?);
            Ok(())
        });
    };
    let look = if is_running {
        "opacity-60"
    } else {
        "cursor-pointer"
    };
    rsx! {
        label { class: "relative {class} {look} focus-within:ring-2 focus-within:ring-ring",
            {children}
            input { id, class: "sr-only", r#type: "file", aria_label: label, accept: PICTURE_TYPES, disabled: is_running, onchange: start }
        }
    }
}
