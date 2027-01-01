use dioxus::prelude::*;

use super::carousel::{use_track_ends, ShowPanelTitle, ShowTrack, ShowTrackArrows, PANEL};
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_tiktok::{TikTokFigures, TikTokPoint, TikTokProfile, TikTokVideo};
use crate::ui::icon::{IconName, ShowIcon};
use crate::views::format::format_count;

const TRACK_ID: &str = "shop-tiktok-videos";
const MOST_VIDEOS: usize = 12;
const NOTE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const FACT: &str = "flex flex-col gap-0.5 rounded-xl bg-muted/60 px-3 py-2";
const PROFILE_URL: &str = "https://www.tiktok.com/@";

pub fn find_follower_change(history: &[TikTokPoint]) -> Option<i64> {
    let counts: Vec<i64> = history
        .iter()
        .filter_map(|point| point.follower_count)
        .collect();
    let (first, last) = (counts.first()?, counts.last()?);
    (counts.len() > 1).then_some(last - first)
}

pub fn format_change(change: i64) -> String {
    let sign = if change > 0 { "+" } else { "" };
    format!("{sign}{}", format_count(change))
}

pub fn list_top_videos(videos: &[TikTokVideo]) -> Vec<TikTokVideo> {
    let mut sorted = videos.to_vec();
    sorted.sort_by_key(|video| std::cmp::Reverse(video.play_count.unwrap_or_default()));
    sorted.truncate(MOST_VIDEOS);
    sorted
}

fn format_optional(count: Option<i64>) -> String {
    count.map_or_else(|| "–".to_string(), format_count)
}

#[component]
fn ShowTiktokFact(label: &'static str, value: String, change: Option<String>) -> Element {
    rsx! {
        div { class: FACT,
            span { class: "text-[0.9375rem] text-muted-foreground", "{label}" }
            span { class: "text-base font-semibold tabular-nums text-foreground", "{value}" }
            if let Some(change) = change {
                span { class: "text-[0.9375rem] tabular-nums text-muted-foreground", "{change} in this period" }
            }
        }
    }
}

#[component]
fn ShowVideoTile(handle: String, video: TikTokVideo) -> Element {
    let link = format!("{PROFILE_URL}{handle}/video/{}", video.id);
    let caption = video.caption.clone().unwrap_or_default();
    rsx! {
        a { class: "flex w-36 shrink-0 snap-start flex-col gap-1.5", href: "{link}", target: "_blank", rel: "noopener noreferrer",
            div { class: "relative aspect-[9/16] overflow-hidden rounded-xl bg-muted",
                if let Some(cover) = video.cover_url.clone() {
                    img { class: "size-full object-cover", src: "{cover}", alt: "{caption}", loading: "lazy" }
                }
                span { class: "absolute bottom-1.5 left-1.5 inline-flex items-center gap-1 rounded-md bg-black/60 px-1.5 py-0.5 text-[0.9375rem] font-medium tabular-nums text-white",
                    ShowIcon { name: IconName::Play, class: "size-3" }
                    "{format_optional(video.play_count)}"
                }
            }
            p { class: "line-clamp-2 text-[0.9375rem] leading-6 text-foreground", "{caption}" }
        }
    }
}

#[component]
fn ShowTiktokProfile(profile: TikTokProfile, change: Option<i64>) -> Element {
    let ends = use_track_ends();
    let videos = list_top_videos(&profile.videos);
    let handle = profile.handle.clone();
    rsx! {
        div { class: "grid grid-cols-3 gap-2",
            ShowTiktokFact { label: "Followers", value: format_optional(profile.follower_count), change: change.map(format_change) }
            ShowTiktokFact { label: "Likes", value: format_optional(profile.like_count) }
            ShowTiktokFact { label: "Videos", value: format_optional(profile.video_count) }
        }
        if videos.is_empty() {
            p { class: NOTE, "TikTok does not show the video list of this account to kilat" }
        } else {
            div { class: "flex items-center justify-between",
                ShowPanelTitle { icon: IconName::Play, title: "Most played recent videos" }
                ShowTrackArrows { id: TRACK_ID, ends }
            }
            ShowTrack { id: TRACK_ID, ends,
                for video in videos {
                    ShowVideoTile { key: "{video.id}", handle: handle.clone(), video }
                }
            }
        }
    }
}

#[component]
pub fn ShowShopTiktok(id: String) -> Element {
    let path = format!("/shops/{id}/tiktok");
    let figures = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<TikTokFigures>(&path).await }
    });
    let Some(figures) = figures.read().clone().and_then(Result::ok) else {
        return rsx! {};
    };
    let Some(handle) = figures.handle.clone() else {
        return rsx! {};
    };
    let change = find_follower_change(&figures.history);
    rsx! {
        section { class: PANEL, aria_label: "TikTok",
            div { class: "flex items-center justify-between gap-2",
                ShowPanelTitle { icon: IconName::Users, title: "TikTok" }
                a { class: "text-[0.9375rem] font-medium text-foreground hover:underline", href: "{PROFILE_URL}{handle}", target: "_blank", rel: "noopener noreferrer", "@{handle}" }
            }
            if let Some(profile) = figures.profile {
                ShowTiktokProfile { profile, change }
            } else {
                p { class: NOTE, "kilat reads this TikTok account on its next visit" }
            }
        }
    }
}

#[cfg(test)]
#[path = "tiktok_tests.rs"]
mod tests;
