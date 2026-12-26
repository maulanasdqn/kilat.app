use dioxus::prelude::*;

use crate::api::own_brand_calls::load_post_part;
use crate::api::session::use_api;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::video::scene_card::ShowSceneCard;
use crate::views::video::scene_check::ShowSceneCheck;
use crate::views::video::scene_editor::use_scene_editor;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_words::format_length;
use crate::views::video::scene_words::format_save_state;
use crate::views::video::video_actions::ShowVideoActions;

const CHOICE: &str = "min-h-11 cursor-pointer text-left text-base font-semibold text-foreground \
    hover:underline";

#[component]
pub fn ShowVideoPage(id: ReadSignal<String>) -> Element {
    let found = use_api(move || async move {
        load_post_part::<PostVideo>((&id(), &format!("/posts/{id}/video"))).await
    });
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
    let toasts = use_toasts();
    let max_scenes = video.max_scenes;
    let editor = use_scene_editor(video);
    let scenes = (editor.scenes)();
    let has_old_words = editor.video.read().has_old_words;
    let has_old_price = editor.video.read().has_old_price;
    let claim = editor.video.read().claims.first().cloned();
    let is_empty = scenes.iter().any(Scene::is_empty);
    let rows: Vec<_> = scenes.iter().cloned().enumerate().collect();
    rsx! {
        ShowVideoTop { editor }
        if let Some(claim) = claim {
            ShowSceneCheck { key: "{claim.sentence}", claim, editor }
        }
        if has_old_price {
            p { role: "status", class: "rounded-lg border border-warning p-4 text-base leading-6 text-foreground", "Your video file still has the old price. Make your video again" }
        }
        if has_old_words {
            ShowOldWords { editor, toasts }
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
        ShowVideoActions { editor }
    }
}

#[component]
fn ShowOldWords(editor: SceneEditor, toasts: Toasts) -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-1 rounded-lg bg-muted p-4",
            p { class: "text-base leading-6 text-foreground", "You changed the words of your post. This video still has the words from before" }
            div { class: "flex flex-wrap gap-x-6",
                button { r#type: "button", class: CHOICE, onclick: move |_| editor.load_post_words(toasts), "Use the new words" }
                button { r#type: "button", class: CHOICE, onclick: move |_| editor.save_own_words(), "Keep the words of the video" }
            }
        }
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
    let state = format_save_state((editor.state)());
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
