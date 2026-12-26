use dioxus::prelude::*;

use crate::api::media::find_image_source;
use crate::api::video_calls::load_video_news;
use crate::api::video_types::FileState;
use crate::api::video_types::VideoNews;
use crate::browser::wait_for_millis;
use crate::browser::wait_for_return;
use crate::route::Route;
use crate::views::video::format_time_left;
use crate::views::waiting::home_work::HomeWork;
use crate::views::waiting::item::ShowWaitingItem;
use crate::views::waiting::waiting_words::WaitingItem;

const POLL_MILLIS: u32 = 3_000;

fn build_video_item(news: &VideoNews) -> WaitingItem {
    let name = &news.name;
    let (title, detail, label) = match news.state {
        FileState::Ready => ("Your video is ready", name.clone(), "Watch it"),
        FileState::Failed => ("Your video did not work", name.clone(), "Try again"),
        _ => {
            let time = format_time_left(news.seconds_left);
            let detail = format!("{name}. {time}");
            ("We make your video", detail, "See when it is ready")
        }
    };
    WaitingItem {
        title: title.to_string(),
        detail,
        label: label.to_string(),
        to: Route::VideoFilePage {
            id: news.post_id.clone(),
        },
        image: find_image_source(news.image_key.as_deref(), None),
        has_problem: news.state == FileState::Failed,
        late: Vec::new(),
    }
}

#[component]
pub fn ShowHomeVideo(mut work: Signal<HomeWork>) -> Element {
    let mut news = use_signal(Vec::<VideoNews>::new);
    use_future(move || async move {
        loop {
            if let Ok(found) = load_video_news().await {
                let has_video = !found.is_empty();
                news.set(found);
                if work.peek().has_video != has_video {
                    work.write().has_video = has_video;
                }
            }
            if news.peek().iter().any(|row| row.state.is_open()) {
                wait_for_millis(POLL_MILLIS).await;
            } else {
                wait_for_return().await;
            }
        }
    });
    let Some(item) = news.read().first().map(build_video_item) else {
        return rsx! {};
    };
    let title = item.title.clone();
    rsx! {
        section { class: "mt-4", aria_label: "{title}",
            ShowWaitingItem { item, is_first: true }
        }
    }
}
