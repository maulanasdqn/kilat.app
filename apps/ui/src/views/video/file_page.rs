use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::media::build_small_source;
use crate::api::post_types::Post;
use crate::api::video_calls::load_video_state;
use crate::api::video_calls::start_video_file;
use crate::api::video_types::FileState;
use crate::api::video_types::VideoFile;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::use_end_focus;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::use_one_post;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::video::file_ready::ShowReadyVideo;
use crate::views::video::file_words::format_wait;
use crate::views::video::file_words::list_steps;

const POLL_MILLIS: u32 = 2_000;

type FoundFile = Option<Result<Option<VideoFile>, ApiError>>;

fn use_file_state(id: ReadSignal<String>) -> Signal<FoundFile> {
    let mut found: Signal<FoundFile> = use_signal(|| None);
    use_future(move || async move {
        loop {
            let answer = load_video_state(&id()).await;
            if answer.is_ok() || found.peek().is_none() {
                found.set(Some(answer));
            }
            wait_for_millis(POLL_MILLIS).await;
            let is_over = |file: &VideoFile| !file.state.is_open();
            while matches!(&*found.peek(), Some(Ok(Some(file))) if is_over(file)) {
                wait_for_millis(POLL_MILLIS).await;
            }
        }
    });
    found
}

#[component]
pub fn ShowVideoFile(id: ReadSignal<String>) -> Element {
    let mut found = use_file_state(id);
    use_end_focus(matches!(&*found.read(), Some(Ok(Some(file))) if file.state.is_open()));
    let mut loaded = use_one_post(id);
    let post = loaded().and_then(Result::ok);
    let on_post = use_callback(move |post: Post| loaded.set(Some(Ok(post))));
    let to = Route::VideoPage { id: id() };
    let on_change = use_callback(move |file: Option<VideoFile>| found.set(Some(Ok(file))));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match found() {
                None => rsx! {
                    ShowBackLink { to, label: "Your video" }
                    ShowLoadingRows {}
                },
                Some(Err(error)) => rsx! {
                    ShowBackLink { to, label: "Your video" }
                    ShowErrorText { error }
                },
                Some(Ok(None)) => rsx! {
                    ShowBackLink { to: to.clone(), label: "Your video" }
                    h1 { class: TITLE, "This video is not made yet" }
                    Link { to, class: MAIN, "Read your video first" }
                },
                Some(Ok(Some(file))) => rsx! { ShowFile { id, file, post, on_post, on_change } },
            }
        }
    }
}

#[component]
fn ShowFile(
    id: ReadSignal<String>,
    file: VideoFile,
    post: Option<Post>,
    on_post: EventHandler<Post>,
    on_change: EventHandler<Option<VideoFile>>,
) -> Element {
    match file.state {
        FileState::Waiting | FileState::Running => rsx! { ShowFileWait { id, file, post } },
        FileState::Ready => rsx! { ShowReadyVideo { id, file, post, on_post } },
        FileState::Failed => rsx! { ShowFailedVideo { id, file, on_change } },
    }
}

#[component]
fn ShowFileWait(id: ReadSignal<String>, file: VideoFile, post: Option<Post>) -> Element {
    let image = post.and_then(|post| post.product.image_source());
    let image = image.map(build_small_source);
    rsx! {
        ShowBackLink { to: Route::VideoPage { id: id() }, label: "Your video" }
        if let Some(image) = image {
            img { class: "mx-auto aspect-[2/3] w-[12.5rem] rounded-lg object-cover opacity-60", src: "{image}", alt: "" }
        }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "We make your video" }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "{format_wait(&file)}" }
        }
        ul { class: "flex flex-col gap-6",
            for (label , state) in list_steps(file.state) {
                {
                    let look = match state {
                        "Now" => ("font-semibold text-foreground", "font-semibold text-warning"),
                        "Done" => ("text-foreground", "text-muted-foreground"),
                        _ => ("text-muted-foreground", "text-muted-foreground"),
                    };
                    rsx! {
                        li { key: "{label}", class: "flex items-center justify-between gap-4 text-base leading-6",
                            span { class: look.0, "{label}" }
                            span { class: "text-[0.9375rem] {look.1}", "{state}" }
                        }
                    }
                }
            }
        }
        ShowActionBar {
            ShowMainPart { Link { to: Route::Create {}, class: SECOND, "Write a post while you wait" } }
        }
    }
}

#[component]
fn ShowFailedVideo(
    id: ReadSignal<String>,
    file: VideoFile,
    on_change: EventHandler<Option<VideoFile>>,
) -> Element {
    let attempt = use_attempt();
    let pages = use_navigator();
    let start = move |_| {
        attempt.start(async move {
            let started = start_video_file(&id()).await?;
            if started.claims.is_empty() {
                on_change.call(started.file);
            } else {
                pages.push(Route::VideoPage { id: id() });
            }
            Ok(())
        });
    };
    let problem = file.problem.unwrap_or_default();
    rsx! {
        ShowBackLink { to: Route::VideoPage { id: id() }, label: "Your video" }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "Your video did not work" }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "{problem}" }
            p { class: "text-base leading-6 text-muted-foreground", "You used no credits. Your words are still here" }
        }
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "Try again" }
            }
            Link { to: Route::VideoPage { id: id() }, class: SECOND, "Change the video" }
        }
    }
}
