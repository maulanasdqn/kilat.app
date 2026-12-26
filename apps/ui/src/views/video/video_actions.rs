use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::api::video_calls::start_video_file;
use crate::api::video_types::Scene;
use crate::browser::scroll_to_part;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::video::file_words::find_file_action;
use crate::views::video::file_words::FileAction;
use crate::views::video::player::ShowPlayer;
use crate::views::video::scene_check::SCENE_CHECK;
use crate::views::video::scene_editor::SceneEditor;
use crate::views::video::scene_saver::SaveState;

const FREE_LINE: &str = "This video costs no credits. New words later are free too";
const PLAN_LINE: &str = "A plan makes new videos again. Your scenes stay here";

#[component]
pub fn ShowVideoActions(editor: SceneEditor) -> Element {
    let mut is_playing = use_signal(|| false);
    let scenes = (editor.scenes)();
    let is_empty = scenes.iter().any(Scene::is_empty);
    rsx! {
        ShowActionBar {
            button { r#type: "button", class: SECOND, disabled: is_empty, onclick: move |_| is_playing.set(true), "Play my video" }
            ShowFileButton { editor, is_empty }
        }
        if is_playing() {
            ShowPlayer { post_id: editor.video.read().post_id.clone(), scenes, on_close: move |()| is_playing.set(false) }
        }
    }
}

fn use_file_start(editor: SceneEditor) -> (Attempt, EventHandler<()>) {
    let attempt = use_attempt();
    let pages = use_navigator();
    let mut saved = editor.video;
    let start = use_callback(move |()| {
        let id = saved.peek().post_id.clone();
        attempt.start(async move {
            let started = start_video_file(&id).await?;
            let can_go = started.claims.is_empty();
            saved.set(started);
            if can_go {
                pages.push(Route::VideoFilePage { id });
            }
            Ok(())
        });
    });
    (attempt, start)
}

#[component]
fn ShowFileButton(editor: SceneEditor, is_empty: bool) -> Element {
    let (attempt, start) = use_file_start(editor);
    let video = editor.video.read();
    let is_saved = (editor.state)() == SaveState::Saved;
    let has_claims = !video.claims.is_empty();
    let is_over = use_session().find_plan_end().is_some();
    let is_closed = is_empty || !is_saved || attempt.is_running();
    let to = Route::VideoFilePage {
        id: video.post_id.clone(),
    };
    rsx! {
        ShowProblemBox { attempt }
        match find_file_action(video.file.as_ref()) {
            FileAction::Make | FileAction::Watch if has_claims => rsx! {
                ShowMainPart { button { r#type: "button", class: MAIN, onclick: move |_| scroll_to_part(SCENE_CHECK), "Check one sentence first" } }
            },
            FileAction::Make if is_over => rsx! {
                div { class: "flex flex-col gap-1 short:contents",
                    ShowMainPart { Link { to: Route::EmptyCredits { posts: 0, post: String::new() }, class: MAIN, "See the plans" } }
                    p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "{PLAN_LINE}" }
                }
            },
            FileAction::Make => rsx! {
                div { class: "flex flex-col gap-1 short:contents",
                    ShowMainPart { button { r#type: "button", class: MAIN, disabled: is_closed, onclick: move |_| start.call(()), "Make my video" } }
                    p { class: "text-center text-[0.9375rem] leading-6 text-muted-foreground", "{FREE_LINE}" }
                }
            },
            FileAction::Watch if is_saved => rsx! {
                ShowMainPart { Link { to, class: MAIN, "Watch my video" } }
            },
            FileAction::Watch => rsx! {
                ShowMainPart { button { r#type: "button", class: MAIN, disabled: true, "Watch my video" } }
            },
            FileAction::Wait => rsx! {
                ShowMainPart { Link { to, class: MAIN, "See when it is ready" } }
            },
        }
    }
}
