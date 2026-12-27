use dioxus::prelude::*;

use crate::api::media::find_image_source;
use crate::api::result_types::NextPost;
use crate::api::result_types::ResultPage;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::create::ShowPostPicture;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::results::next_words::format_first_help;
use crate::views::results::next_words::format_next_detail;
use crate::views::results::next_words::format_next_title;

const LINE: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowNoResults(page: ResultPage) -> Element {
    let can_write = !use_session().is_brand_waiting();
    if let Some(next) = page.next {
        return rsx! { ShowNextPost { next } };
    }
    if page.has_posts {
        return rsx! {
            p { role: "status", class: LINE, "No post went out in the last {page.days} days" }
        };
    }
    rsx! {
        p { role: "status", class: LINE, "Your results come here after your first post" }
        if can_write {
            Link { to: Route::Create {}, class: "{SECOND} sm:max-w-xs", "Write a post" }
        }
    }
}

#[component]
fn ShowNextPost(next: NextPost) -> Element {
    let image = find_image_source(next.image_key.as_deref(), next.image_url.as_deref());
    let to = Route::PhonePost {
        id: next.post_id.clone(),
    };
    let help = format_first_help(&next);
    rsx! {
        article { class: "flex max-w-xl flex-col gap-4 rounded-lg bg-muted p-4",
            ShowPostPicture { image, class: "aspect-[2/1] w-full" }
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_next_title(&next)}" }
                p { class: "break-words text-base leading-6 text-foreground/80", "{format_next_detail(&next)}" }
            }
            Link { to, class: MAIN, "Look at the post" }
        }
        p { class: "{LINE} max-w-xl", "{help}" }
    }
}
