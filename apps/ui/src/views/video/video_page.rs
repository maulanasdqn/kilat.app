use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::MAIN;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::video::player::ShowPlayer;
use crate::views::video::scene_card::ShowSceneCard;
use crate::views::video::scene_check::ShowSceneCheck;
use crate::views::video::scene_editor::use_scene_editor;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_words::format_length;

#[component]
pub fn ShowVideoPage(id: ReadSignal<String>) -> Element {
    let found =
        use_api(
            move || async move { fetch_json::<PostVideo>(&format!("/posts/{id}/video")).await },
        );
    let video = found.read().clone();
    let to = Route::PostPage { id: id() };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match video {
                None => rsx! {
                    ShowBackLink { to, label: "Your post" }
                    ShowLoadingRows {}
                },
                Some(Err(error)) => rsx! {
                    ShowBackLink { to, label: "Your post" }
                    ShowErrorText { error }
                },
                Some(Ok(video)) => rsx! { ShowScenes { key: "{video.post_id}", video } },
            }
        }
    }
}

#[component]
fn ShowScenes(video: PostVideo) -> Element {
    let max_scenes = video.max_scenes;
    let editor = use_scene_editor(video);
    let scenes = (editor.scenes)();
    let claim = editor.video.read().claims.first().cloned();
    let is_empty = scenes.iter().any(Scene::is_empty);
    let rows: Vec<_> = scenes.iter().cloned().enumerate().collect();
    rsx! {
        ShowVideoTop { editor }
        if let Some(claim) = claim {
            ShowSceneCheck { key: "{claim.sentence}", claim, editor }
        }
        div { class: "flex flex-col gap-3",
            for (place , scene) in rows {
                ShowSceneCard { key: "{place}", scene, place, editor }
            }
            if scenes.len() < max_scenes && !is_empty {
                button { r#type: "button", class: TEXT_LINK, onclick: move |_| editor.add(), "Add a scene" }
            }
        }
        if let Some(problem) = (editor.problem)() {
            p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
        }
        ShowVideoActions { scenes, is_empty }
    }
}

#[component]
fn ShowVideoTop(editor: SceneEditor) -> Element {
    let video = editor.video.read();
    let to = Route::PostPage {
        id: video.post_id.clone(),
    };
    let title = video.title.clone();
    let length = format_length(&editor.scenes.read());
    let state = if (editor.is_saving)() {
        "kilat saves your video…"
    } else {
        "Saved"
    };
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to, label: "Your post" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "{state}" }
        }
        div { class: "flex flex-col gap-1",
            h1 { class: "break-words text-2xl font-bold leading-8 tracking-tight text-foreground", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{length}" }
        }
    }
}

#[component]
fn ShowVideoActions(scenes: Vec<Scene>, is_empty: bool) -> Element {
    let mut is_playing = use_signal(|| false);
    rsx! {
        div { class: "sticky bottom-0 z-20 -mx-4 flex flex-col gap-1 border-t border-border bg-background px-4 pb-3 pt-3 sm:mx-0 sm:px-0",
            button { r#type: "button", class: MAIN, disabled: is_empty, onclick: move |_| is_playing.set(true), "Play my video" }
            p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "New words and a new order cost no credits" }
        }
        if is_playing() {
            ShowPlayer { scenes, on_close: move |()| is_playing.set(false) }
        }
    }
}
