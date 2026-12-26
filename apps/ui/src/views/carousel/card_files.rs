use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::views::carousel::card_row::list_card_names;

const ACTION: &str = "inline-flex min-h-11 cursor-pointer items-center self-start \
    text-[0.9375rem] font-semibold text-foreground hover:underline";

#[component]
pub fn ShowCardFiles(post: Post) -> Element {
    let paths = post.list_card_paths(None).into_iter();
    let rows = paths.zip(list_card_names(&post)).enumerate();
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "Your pictures" }
            ul { class: "grid grid-cols-3 gap-3",
                for (place , (path , name)) in rows {
                    li { key: "{place}", class: "flex flex-col gap-1",
                        img { class: "aspect-[4/5] w-full rounded-lg bg-muted object-cover", src: "{path}", alt: "{name}" }
                        a { href: "{path}&is_download=true", class: ACTION, download: "", aria_label: "Download picture {place + 1}", "Download" }
                    }
                }
            }
        }
    }
}
