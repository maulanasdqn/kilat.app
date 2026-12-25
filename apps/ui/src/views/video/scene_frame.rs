use dioxus::prelude::*;

use crate::api::scene_look::LookPhoto;
use crate::api::scene_look::LookRow;
use crate::api::scene_look::RowPlace;
use crate::api::scene_look::SceneLook;
use crate::views::text_language::find_text_language;

const FRAME_WIDTH: u32 = 1080;
const FRAME_HEIGHT: u32 = 1920;
const FULL: f64 = 100.0;
const CORNER: u32 = 24;
const SHADE_RISE: u32 = 420;
const MOVES: usize = 4;

fn format_size(value: u32) -> String {
    let share = f64::from(value) * FULL / f64::from(FRAME_WIDTH);
    format!("{share:.3}cqw")
}

pub fn format_photo_style(photo: LookPhoto) -> String {
    let [left, top, width, height] =
        [photo.left, photo.top, photo.width, photo.height].map(format_size);
    let corner = format_size(if photo.has_motion { 0 } else { CORNER });
    format!("left: {left}; top: {top}; width: {width}; height: {height}; border-radius: {corner}")
}

pub fn format_row_style(row: &LookRow) -> String {
    let left = format_size(row.left);
    let right = format_size(FRAME_WIDTH.saturating_sub(row.left));
    let top = format_size(row.top);
    let bottom = format_size(FRAME_HEIGHT.saturating_sub(row.top));
    let place = match row.place {
        RowPlace::BottomLeft => format!("left: {left}; bottom: {bottom}"),
        RowPlace::BottomRight => format!("right: {right}; bottom: {bottom}; text-align: right"),
        RowPlace::MiddleLeft => format!("left: {left}; top: {top}; transform: translateY(-50%)"),
        RowPlace::MiddleRight => {
            format!("right: {right}; top: {top}; transform: translateY(-50%); text-align: right")
        }
        RowPlace::TopCenter => format!("left: 0; right: 0; top: {top}; text-align: center"),
    };
    let size = format_size(row.size);
    let weight = row.weight;
    format!("{place}; font-size: {size}; font-weight: {weight}; line-height: 1.21")
}

fn format_shade_style(top: u32) -> String {
    let rise = format_size(SHADE_RISE);
    let top = format_size(top);
    format!(
        "top: {top}; background: linear-gradient(to bottom, rgb(0 0 0 / 0), \
        rgb(0 0 0 / 0.7) {rise}, rgb(0 0 0 / 0.95))"
    )
}

#[component]
pub fn ShowSceneFrame(look: SceneLook, place: usize, is_playing: bool) -> Element {
    let image = look.image_source();
    let photo = look.photo.zip(image);
    rsx! {
        div { class: "relative aspect-[9/16] w-full overflow-hidden rounded-lg", style: "container-type: inline-size; background: {look.back}; color: {look.paint}",
            if let Some((photo, image)) = photo {
                ShowScenePhoto { photo, image, place, seconds: look.seconds, is_playing }
            }
            if let Some(top) = look.shade_top {
                div { class: "absolute inset-x-0 bottom-0", style: "{format_shade_style(top)}" }
            }
            for row in look.rows {
                p { class: "absolute whitespace-nowrap", style: "{format_row_style(&row)}", dir: "auto", lang: find_text_language(&row.lines.join(" ")),
                    for line in row.lines.iter() {
                        span { class: "block", "{line} " }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowScenePhoto(
    photo: LookPhoto,
    image: String,
    place: usize,
    seconds: u32,
    is_playing: bool,
) -> Element {
    let state = if is_playing { "running" } else { "paused" };
    let motion = format!(
        "animation-duration: {}s; animation-play-state: {state}",
        seconds.max(1)
    );
    let class = if photo.has_motion {
        format!("motion-scene motion-scene-{}", place % MOVES)
    } else {
        "size-full".to_string()
    };
    rsx! {
        div { class: "absolute overflow-hidden bg-white", style: "{format_photo_style(photo)}",
            div { class, style: "{motion}",
                img { class: "size-full object-cover", src: "{image}", alt: "" }
            }
        }
    }
}

#[cfg(test)]
#[path = "scene_frame_tests.rs"]
mod tests;
