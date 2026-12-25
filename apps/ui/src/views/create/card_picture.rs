use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::picture_sheet::ShowPictureSheet;

const PLACE: &str = "relative lg:absolute lg:left-0 lg:top-0 lg:w-[46%]";
const IMAGE: &str = "max-h-[40dvh] min-h-36 w-full bg-background object-contain \
    lg:max-h-[min(35rem,calc(100dvh-10rem))] lg:rounded-lg lg:bg-muted";
const CHANGE: &str =
    "absolute bottom-3 right-3 inline-flex h-11 cursor-pointer items-center gap-2 \
    rounded-full bg-black/75 px-4 text-[0.9375rem] font-semibold text-white outline-none \
    hover:bg-black focus-visible:ring-2 focus-visible:ring-white";
const ADD: &str = "inline-flex h-12 cursor-pointer items-center gap-2 rounded-lg border \
    border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-background";

pub fn can_change_picture(post: &Post) -> bool {
    let is_ready = post.state == PostState::Ready && post.moved.is_none();
    is_ready && !post.is_out() && !post.send.is_sending
}

#[component]
pub fn ShowCardPicture(post: Post, can_change: bool, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let title = post.product.title.clone();
    rsx! {
        if let Some(image) = post.product.image_source() {
            div { class: PLACE,
                img { class: IMAGE, src: "{image}", alt: "{title}", referrerpolicy: "no-referrer" }
                if can_change {
                    button { r#type: "button", class: CHANGE, onclick: move |_| is_open.set(true),
                        ShowIcon { name: IconName::Image, class: "size-4" }
                        "Change the picture"
                    }
                }
            }
        } else if can_change {
            div { class: "grid min-h-36 place-items-center border-b border-border",
                button { r#type: "button", class: ADD, onclick: move |_| is_open.set(true),
                    ShowIcon { name: IconName::Image, class: "size-4" }
                    "Add a picture"
                }
            }
        }
        if is_open() {
            ShowPictureSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}
