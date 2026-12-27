use dioxus::prelude::*;

use crate::api::post_types::PostProduct;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::ShowPostPicture;
use crate::views::week::chosen::ChosenIdea;
use crate::views::week::idea_words::format_idea_reason;

fn format_detail(idea: &ChosenIdea) -> String {
    if idea.is_changed {
        return "You chose this product".to_string();
    }
    let reason = idea.reason.as_ref().map(format_idea_reason);
    reason.unwrap_or_else(|| "Your own idea".to_string())
}

#[component]
pub fn ShowIdeaRow(
    idea: ChosenIdea,
    price: Option<String>,
    on_open: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let title = idea.format_title();
    let detail = format_detail(&idea);
    let detail = price.map_or_else(|| detail.clone(), |price| format!("{detail}, {price}"));
    let image = idea.product.as_ref().and_then(PostProduct::image_source);
    rsx! {
        li { class: "flex items-start gap-2",
            button { r#type: "button", class: "group relative flex min-w-0 flex-1 cursor-pointer items-start gap-4 rounded-lg py-4 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring", onclick: move |_| on_open.call(()),
                span { class: "sr-only", "Change" }
                ShowPostPicture { image, class: "size-14" }
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground group-hover:underline", "{title}" }
                    span { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
                }
            }
            button { r#type: "button", class: "mt-4 grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Remove “{title}”", onclick: move |_| on_remove.call(()), ShowIcon { name: IconName::X } }
        }
    }
}
