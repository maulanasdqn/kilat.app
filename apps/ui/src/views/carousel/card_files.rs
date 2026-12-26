use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::views::carousel::card_row::list_card_names;

const ACTION: &str = "inline-flex min-h-11 cursor-pointer items-center self-start \
    text-[0.9375rem] font-semibold text-foreground hover:underline";

#[component]
pub fn ShowCardFiles(post: Post, place: PostPlace) -> Element {
    let names = list_card_names(&post);
    let rows = post.list_place_cards(Some(place)).into_iter();
    let rows = rows.filter_map(|(card, path)| Some((card, path, names.get(card)?.clone())));
    let is_part = post.count_cards() > post.list_card_paths(Some(place)).len();
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "Your pictures" }
            if is_part {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{place.get_name()} takes 4 pictures. The last one stays, because it says what to do next" }
            }
            ul { class: "grid grid-cols-3 gap-3",
                for (card , path , name) in rows {
                    li { key: "{card}", class: "flex flex-col gap-1",
                        img { class: "aspect-[4/5] w-full rounded-lg bg-muted object-cover", src: "{path}", alt: "{name}" }
                        a { href: "{path}&is_download=true", class: ACTION, download: "", aria_label: "Download picture {card + 1}", "Download" }
                    }
                }
            }
        }
    }
}
