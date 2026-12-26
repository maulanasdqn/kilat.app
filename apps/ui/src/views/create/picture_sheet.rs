use dioxus::prelude::*;

use crate::api::media::build_small_source;
use crate::api::media::find_image_source;
use crate::api::picture_calls::load_pictures;
use crate::api::picture_calls::save_picture;
use crate::api::picture_calls::PictureChoice;
use crate::api::picture_calls::PostPicture;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::own_picture::ShowAddTile;
use crate::views::create::post_ready::MAIN;
use crate::views::load_state::ShowErrorText;

const TITLE: &str = "Choose a picture";
const PART: &str = "text-base font-semibold leading-6 text-foreground";
const GRID: &str = "grid grid-cols-3 gap-2 sm:grid-cols-4";
const TILE: &str = "h-24 w-full overflow-hidden rounded-lg";

pub fn list_own_tiles(choice: &PictureChoice, added: &[String]) -> Vec<PostPicture> {
    let mut rows: Vec<PostPicture> = Vec::new();
    let new = added.iter().map(|key| PostPicture {
        image_key: key.clone(),
        image_url: None,
    });
    for row in new.chain(choice.own.iter().cloned()) {
        if !rows.iter().any(|known| known.image_key == row.image_key) {
            rows.push(row);
        }
    }
    rows
}

pub fn find_current(post: &Post, choice: &PictureChoice) -> Option<String> {
    let key = post.product.image_key.clone().filter(|key| !key.is_empty());
    let has_link = post.product.image_url.is_some();
    let first = choice.shop.first().filter(|_| has_link);
    key.or_else(|| first.map(|row| row.image_key.clone()))
}

#[component]
pub fn ShowPictureSheet(
    post: Post,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    let id = post.id.clone();
    let found = use_api(move || {
        let id = id.clone();
        async move { load_pictures(&id).await }
    });
    let answer = found.read().clone();
    rsx! {
        ShowSheet { label: TITLE, on_close,
            ShowSheetHead { title: TITLE, on_close }
            match answer {
                None => rsx! { p { role: "status", class: "text-base leading-6 text-muted-foreground", "kilat looks for your pictures…" } },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(choice)) => rsx! { ShowPictureChoice { post, choice, on_change, on_close } },
            }
        }
    }
}

#[component]
fn ShowPictureChoice(
    post: Post,
    choice: PictureChoice,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let mut added = use_signal(Vec::<String>::new);
    let current = use_hook(|| find_current(&post, &choice));
    let first = current.clone();
    let mut chosen = use_signal(move || first);
    let own = list_own_tiles(&choice, &added.read());
    let id = post.id.clone();
    let save = move |()| {
        let (id, key) = (id.clone(), chosen());
        let is_same = key == current;
        attempt.start(async move {
            if let Some(key) = key.filter(|_| !is_same) {
                on_change.call(save_picture(&id, &key).await?);
            }
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        section { class: "flex flex-col gap-2", aria_label: "Your own pictures",
            h3 { class: PART, "Your own pictures" }
            ShowAddTile { class: GRID, tile: "{TILE} flex flex-col gap-1", on_add: move |key: String| { added.write().insert(0, key.clone()); chosen.set(Some(key)); },
                ShowTiles { rows: own, name: "Your picture", chosen }
            }
        }
        if !choice.shop.is_empty() {
            section { class: "flex flex-col gap-2", aria_label: "From your shop",
                h3 { class: "{PART} break-words", "{post.product.title}, from your shop" }
                div { class: GRID, ShowTiles { rows: choice.shop.clone(), name: "Photo of the product", chosen } }
            }
        }
        ShowUseButton { attempt, has_choice: chosen.read().is_some(), on_use: save }
    }
}

#[component]
fn ShowUseButton(attempt: Attempt, has_choice: bool, on_use: EventHandler<()>) -> Element {
    let is_busy = attempt.is_running();
    rsx! {
        div { class: "sticky -bottom-6 -mb-6 flex flex-col gap-3 bg-background pb-6 pt-2",
            ShowProblemBox { attempt }
            button { r#type: "button", class: "{MAIN} shrink-0", disabled: is_busy || !has_choice, onclick: move |_| on_use.call(()),
                if is_busy { "kilat saves your picture…" } else { "Use this picture" }
            }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "The words stay the same. It costs no credits" }
        }
    }
}

#[component]
pub fn ShowTiles(
    rows: Vec<PostPicture>,
    name: &'static str,
    chosen: Signal<Option<String>>,
) -> Element {
    rsx! {
        for (position, row) in rows.into_iter().enumerate() {
            ShowTile { key: "{row.image_key}", label: "{name} {position + 1}", row, chosen }
        }
    }
}

#[component]
fn ShowTile(label: String, row: PostPicture, chosen: Signal<Option<String>>) -> Element {
    let key = row.image_key.clone();
    let is_chosen = chosen.read().as_ref() == Some(&key);
    let source = match row.image_url {
        Some(url) => Some(url),
        None => find_image_source(Some(&key), None),
    };
    let source = source.map(build_small_source).unwrap_or_default();
    let mut is_broken = use_signal(|| false);
    if is_broken() {
        return rsx! {};
    }
    let look = if is_chosen {
        "border-2 border-primary"
    } else {
        "border border-border"
    };
    rsx! {
        button { r#type: "button", class: "{TILE} {look} relative cursor-pointer bg-muted outline-none focus-visible:ring-2 focus-visible:ring-ring", aria_label: "{label}", aria_pressed: is_chosen, onclick: move |_| chosen.set(Some(key.clone())),
            img { class: "size-full object-cover", src: "{source}", alt: "", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            if is_chosen {
                span { aria_hidden: true, class: "absolute right-1 top-1 grid size-6 place-items-center rounded-full bg-primary text-primary-foreground", ShowIcon { name: IconName::Check, class: "size-4" } }
            }
        }
    }
}

#[cfg(test)]
#[path = "picture_sheet_tests.rs"]
mod tests;
