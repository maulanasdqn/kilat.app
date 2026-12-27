use dioxus::prelude::*;

use crate::api::carousel_types::Card;
use crate::api::carousel_types::CardColor;
use crate::api::picture_calls::load_pictures;
use crate::api::picture_calls::PictureChoice;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::views::carousel::card_words::get_words_color;
use crate::views::create::list_own_tiles;
use crate::views::create::ShowAddTile;
use crate::views::create::ShowTiles;

const LOOK: &str = "h-12 min-w-20 flex-1 cursor-pointer rounded-lg border-2 px-3 \
    text-[0.9375rem] font-semibold outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CHOSEN: &str =
    "border-foreground ring-2 ring-foreground ring-offset-2 ring-offset-background";
const TILE: &str = "h-24 w-full overflow-hidden rounded-lg";

#[component]
pub fn ShowCardLooks(post: Post, colors: Vec<CardColor>, card: Signal<Card>) -> Element {
    let mut is_photo = use_signal(|| card.peek().image_key.is_some());
    let current = card.read().color.clone();
    rsx! {
        div { class: "flex flex-wrap gap-3", role: "group", aria_label: "Look",
            for color in colors {
                ShowLook { key: "{color.color}", is_chosen: !is_photo() && color.color == current, color: color.clone(),
                    on_choice: move |()| { is_photo.set(false); let mut card = card.write(); card.color.clone_from(&color.color); card.image_key = None; }
                }
            }
            button { r#type: "button", class: if is_photo() { "{LOOK} {CHOSEN} text-foreground" } else { "{LOOK} border-foreground/40 text-foreground hover:bg-muted" }, aria_pressed: is_photo(), onclick: move |_| is_photo.set(true), "Photo" }
        }
        if is_photo() {
            ShowPhotos { post, card }
        }
    }
}

#[component]
fn ShowLook(color: CardColor, is_chosen: bool, on_choice: EventHandler<()>) -> Element {
    let words = get_words_color(&color.color);
    let edge = if is_chosen { CHOSEN } else { "border-border" };
    rsx! {
        button { r#type: "button", class: "{LOOK} {edge}", style: "background-color: {color.color}; color: {words}", aria_pressed: is_chosen, onclick: move |_| on_choice.call(()), "{color.name}" }
    }
}

#[component]
fn ShowPhotos(post: Post, card: Signal<Card>) -> Element {
    let id = post.id.clone();
    let found = use_api(move || {
        let id = id.clone();
        async move { load_pictures(&id).await }
    });
    let answer = found.read().clone();
    match answer {
        None => rsx! {
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "kilat looks for your pictures…" }
        },
        Some(answer) => rsx! {
            ShowPhotoTiles { choice: answer.unwrap_or_default(), first: post.product.image_key, card }
        },
    }
}

#[component]
fn ShowPhotoTiles(choice: PictureChoice, first: Option<String>, card: Signal<Card>) -> Element {
    let mut added = use_signal(Vec::<String>::new);
    let shown = choice.shop.iter().chain(&choice.own);
    let keys: Vec<String> = shown.map(|row| row.image_key.clone()).collect();
    let start = first.filter(|key| keys.contains(key));
    let start = start.or_else(|| keys.first().cloned());
    let old = card.peek().image_key.clone();
    let mut chosen = use_signal(move || old.or(start));
    use_effect(move || {
        let key = chosen();
        if key.is_some() && key != card.peek().image_key {
            card.write().image_key = key;
        }
    });
    let own = list_own_tiles(&choice, &added.read());
    rsx! {
        ShowAddTile { class: "grid grid-cols-3 gap-2 sm:grid-cols-4", tile: "{TILE} flex flex-col gap-1", on_add: move |key: String| { added.write().insert(0, key.clone()); chosen.set(Some(key)); },
            ShowTiles { rows: choice.shop.clone(), name: "Photo of the product", chosen }
            ShowTiles { rows: own, name: "Your picture", chosen }
        }
    }
}
