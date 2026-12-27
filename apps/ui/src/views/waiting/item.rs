use dioxus::prelude::*;

use crate::views::create::ShowPostPicture;
use crate::views::publish::ShowDeviceWords;
use crate::views::publish::ShowLateCard;
use crate::views::publish::ShowMoveButton;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::waiting::waiting_words::WaitingItem;

#[component]
pub fn ShowWaitingItem(
    item: WaitingItem,
    is_first: bool,
    #[props(default)] on_change: EventHandler<()>,
    children: Element,
) -> Element {
    if item.late.len() > 1 {
        return rsx! { ShowLateCard { posts: item.late, has_title: true } };
    }
    let (frame, button) = if is_first {
        ("rounded-lg bg-muted p-4", MAIN)
    } else {
        ("border-t border-border pt-6", SECOND)
    };
    let look = if item.has_problem {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        article { class: "flex flex-col gap-4 {frame}",
            div { class: "flex items-start gap-4",
                ShowPostPicture { image: item.image, class: "size-18" }
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    h2 { class: "break-words text-lg font-bold leading-[1.625rem] text-foreground", "{item.title}" }
                    p { class: "break-words text-[0.9375rem] leading-6 {look}", ShowDeviceWords { text: item.detail } }
                }
            }
            div { class: "flex flex-wrap gap-3",
                Link { to: item.to, class: "{button} min-w-48 flex-[3] lg:max-w-md",
                    ShowDeviceWords { text: item.label }
                    span { class: "sr-only", ". {item.title}" }
                }
                for post in item.late {
                    ShowMoveButton { key: "{post.id}", post, on_change }
                }
            }
            {children}
        }
    }
}
