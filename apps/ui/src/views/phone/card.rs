use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::browser_phone::PhoneState;
use crate::route::Route;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::phone::choice::PhoneChoice;
use crate::views::phone::parts::ShowMessageSample;
use crate::views::phone::words::format_message_title;
use crate::views::phone::words::format_plan_places;
use crate::views::phone::words::format_plan_time;
use crate::views::publish::MAIN;

const ROW: &str = "flex min-h-12 w-full cursor-pointer items-center border-t border-border \
    text-left text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowPhoneCall(
    post: Post,
    phone: PhoneChoice,
    title: &'static str,
    on_time: EventHandler<()>,
) -> Element {
    let time = format_plan_time(&post);
    rsx! {
        div { class: "flex items-start gap-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-[4.5rem]" }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "{title}" }
                p { role: "status", class: "text-base leading-6 text-foreground/80", "{format_plan_places(&post)}" }
            }
        }
        ShowOfferCard { post: post.clone(), phone, time: time.clone() }
        if post.can_remind {
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "We also email you the link at {time}" }
        }
        div { class: "flex flex-col",
            Link { to: Route::Create {}, class: ROW, "Plan the next one" }
            Link { to: Route::Publish {}, class: ROW, "See my week" }
            button { r#type: "button", class: ROW, onclick: move |_| on_time.call(()), "Change the time" }
        }
    }
}

#[component]
fn ShowOfferCard(post: Post, phone: PhoneChoice, time: String) -> Element {
    let pages = navigator();
    let title = format_message_title(&post.list_hand_places());
    let text = format_post_title(&post);
    let is_install = phone
        .read_look()
        .is_some_and(|look| look.state == PhoneState::Install);
    let id = post.id;
    let start = move |_| {
        if is_install {
            pages.push(Route::Reminders { post: id.clone() });
        } else {
            phone.start();
        }
    };
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-4",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "Do not miss {time}" }
                p { class: "text-base leading-6 text-foreground/80", "Get a reminder on this phone. One tap opens your post, ready to send" }
            }
            ShowMessageSample { title, text }
            button { r#type: "button", class: MAIN, disabled: phone.attempt.is_running(), onclick: start, "Remind me on this phone" }
            ShowProblemBox { attempt: phone.attempt }
        }
    }
}
