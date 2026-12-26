use dioxus::prelude::*;

use crate::api::media::build_small_source;
use crate::api::media::find_image_source;
use crate::api::own_types::BrandSubject;
use crate::api::picture_calls::PostPicture;
use crate::api::post_types::PostRequest;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::own_picture::use_picture_save;
use crate::views::create::own_picture::LOADS;
use crate::views::create::own_picture::PICTURE_FIELD;
use crate::views::create::own_picture::PICTURE_TYPES;
use crate::views::create::site_sheet::ShowSiteSheet;

const SHOWN: usize = 3;
const BUTTON: &str = "flex h-12 min-w-36 flex-1 cursor-pointer items-center justify-center gap-2 \
    rounded-lg border border-foreground/40 px-3 text-base font-semibold text-foreground \
    outline-none hover:bg-muted";

pub fn list_first_pictures(rows: &[PostPicture], chosen: Option<&str>) -> Vec<PostPicture> {
    let mut shown: Vec<PostPicture> = rows.iter().take(SHOWN).cloned().collect();
    let is_chosen = |row: &&PostPicture| Some(row.image_key.as_str()) == chosen;
    let hidden = rows.iter().skip(SHOWN).find(is_chosen);
    if let (Some(hidden), Some(last)) = (hidden, shown.last_mut()) {
        *last = hidden.clone();
    }
    shown
}

pub fn format_picture_line(subject: &BrandSubject, has_own: bool) -> String {
    let website = &subject.website;
    if has_own {
        return format!("Your own pictures, and pictures from {website}");
    }
    format!("We found these on {website}")
}

struct SiteChoice {
    rows: Vec<PostPicture>,
    chosen: Option<String>,
    on_choice: Callback<String>,
    on_add: Callback<String>,
    on_lost: Callback<String>,
}

fn use_site_choice(subject: &BrandSubject, mut draft: Signal<PostRequest>) -> SiteChoice {
    let mut added = use_signal(Vec::<String>::new);
    let mut lost = use_signal(Vec::<String>::new);
    let mut rows = subject.list_pictures(&added.read());
    rows.retain(|row| !lost.read().contains(&row.image_key));
    let first = rows.first().map(|row| row.image_key.clone());
    let chosen = draft.read().image_key.clone().or(first);
    let others = rows.clone();
    let on_lost = use_callback(move |key: String| {
        let next = others.iter().find(|row| row.image_key != key);
        let old = draft.peek().image_key.clone();
        if old.is_none_or(|old| old == key) {
            draft.write().image_key = next.map(|row| row.image_key.clone());
        }
        lost.write().push(key);
    });
    let on_choice = use_callback(move |key: String| draft.write().image_key = Some(key));
    let on_add = use_callback(move |key: String| {
        added.write().insert(0, key.clone());
        on_choice.call(key);
    });
    SiteChoice {
        rows,
        chosen,
        on_choice,
        on_add,
        on_lost,
    }
}

#[component]
pub fn ShowSitePictures(subject: BrandSubject, draft: Signal<PostRequest>) -> Element {
    let mut is_open = use_signal(|| false);
    let choice = use_site_choice(&subject, draft);
    let (rows, chosen) = (choice.rows, choice.chosen);
    let shown = list_first_pictures(&rows, chosen.as_deref());
    let line = format_picture_line(&subject, rows.iter().any(|row| row.image_url.is_none()));
    let count = rows.len();
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "Choose a picture",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-semibold leading-7 text-foreground", "Choose a picture" }
                p { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
            }
            div { class: "grid grid-cols-3 gap-3",
                for (place, row) in shown.into_iter().enumerate() {
                    ShowSiteTile { key: "{row.image_key}", is_chosen: chosen.as_ref() == Some(&row.image_key), label: "Picture {place + 1}", row, on_choice: choice.on_choice, on_lost: choice.on_lost }
                }
            }
            div { class: "flex flex-wrap gap-3",
                if count > SHOWN {
                    button { r#type: "button", class: "{BUTTON} focus-visible:ring-2 focus-visible:ring-ring", onclick: move |_| is_open.set(true), "See all {count}" }
                }
                ShowAddButton { on_add: choice.on_add }
            }
            if is_open() {
                ShowSiteSheet { rows, chosen, on_choice: choice.on_choice, on_close: move |()| is_open.set(false) }
            }
        }
    }
}

#[component]
fn ShowAddButton(on_add: EventHandler<String>) -> Element {
    let (is_saving, problem, save) = use_picture_save(on_add);
    let label = if is_saving() { LOADS } else { "Add my own" };
    rsx! {
        label { class: "relative {BUTTON} focus-within:ring-2 focus-within:ring-ring",
            if !is_saving() {
                ShowIcon { name: IconName::Plus }
            }
            span { aria_hidden: true, "{label}" }
            input { id: PICTURE_FIELD, class: "sr-only", r#type: "file", aria_label: label, accept: PICTURE_TYPES, disabled: is_saving(), onchange: save }
        }
        if !problem().is_empty() {
            p { role: "alert", class: "w-full text-[0.9375rem] leading-6 text-destructive", "{problem}" }
        }
    }
}

#[component]
pub fn ShowSiteTile(
    row: PostPicture,
    label: String,
    is_chosen: bool,
    on_choice: EventHandler<String>,
    on_lost: EventHandler<String>,
) -> Element {
    let key = row.image_key.clone();
    let lost = key.clone();
    let source = row
        .image_url
        .or_else(|| find_image_source(Some(&key), None).map(build_small_source));
    let source = source.unwrap_or_default();
    let look = if is_chosen {
        "border-2 border-foreground p-1"
    } else {
        "border border-border"
    };
    rsx! {
        button { r#type: "button", class: "relative aspect-square w-full cursor-pointer rounded-lg {look} outline-none focus-visible:ring-2 focus-visible:ring-ring", aria_label: "{label}", aria_pressed: is_chosen, onclick: move |_| on_choice.call(key.clone()),
            img { class: "size-full rounded-md bg-muted object-cover", src: "{source}", alt: "", referrerpolicy: "no-referrer", onerror: move |_| on_lost.call(lost.clone()) }
            if is_chosen {
                span { aria_hidden: true, class: "absolute right-1.5 top-1.5 grid size-7 place-items-center rounded-full bg-foreground text-background", ShowIcon { name: IconName::Check, class: "size-4" } }
            }
        }
    }
}

#[cfg(test)]
#[path = "site_picture_tests.rs"]
mod tests;
