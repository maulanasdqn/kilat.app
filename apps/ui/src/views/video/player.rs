use dioxus::prelude::*;

use crate::api::scene_look::SceneLook;
use crate::api::session::use_api;
use crate::api::video_calls::build_scene_looks;
use crate::api::video_types::Scene;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::video::scene_frame::ShowSceneFrame;

const STEP_MILLIS: u32 = 100;
const STEPS_IN_SECOND: u32 = 10;
const FULL: u32 = 100;

#[derive(Clone, Copy, PartialEq)]
struct Playback {
    place: Signal<usize>,
    step: Signal<u32>,
    is_playing: Signal<bool>,
    count: usize,
}

impl Playback {
    fn is_over(self) -> bool {
        !(self.is_playing)() && (self.place)() + 1 == self.count && (self.step)() > 0
    }

    fn take_step(mut self, seconds: u32) {
        self.step += 1;
        if (self.step)() < seconds * STEPS_IN_SECOND {
            return;
        }
        if (self.place)() + 1 < self.count {
            self.place += 1;
            self.step.set(0);
        } else {
            self.is_playing.set(false);
        }
    }

    fn start(mut self) {
        if self.is_over() {
            self.place.set(0);
            self.step.set(0);
        }
        self.is_playing.toggle();
    }

    fn get_label(self) -> &'static str {
        match ((self.is_playing)(), self.is_over()) {
            (true, _) => "Stop here",
            (false, true) => "Play it again",
            _ => "Play",
        }
    }
}

fn use_playback(looks: &[SceneLook]) -> Playback {
    let lengths = use_hook(|| {
        let lengths = looks.iter().map(|look| look.seconds);
        lengths.collect::<Vec<u32>>()
    });
    let playback = Playback {
        place: use_signal(|| 0),
        step: use_signal(|| 0),
        is_playing: use_signal(|| true),
        count: lengths.len(),
    };
    use_future(move || {
        let lengths = lengths.clone();
        async move {
            loop {
                wait_for_millis(STEP_MILLIS).await;
                if (playback.is_playing)() {
                    let seconds = lengths.get((playback.place)()).copied();
                    playback.take_step(seconds.unwrap_or(1));
                }
            }
        }
    });
    playback
}

#[component]
pub fn ShowPlayer(post_id: String, scenes: Vec<Scene>, on_close: EventHandler<()>) -> Element {
    let target = use_hook(|| (post_id, scenes));
    let looks = use_api(move || {
        let (post_id, scenes) = target.clone();
        async move { build_scene_looks(&post_id, &scenes).await }
    });
    let looks = looks.read().clone();
    rsx! {
        ShowSheet { label: "Your video", place: SheetPlace::Front, on_close,
            match looks {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(looks)) => rsx! { ShowPlayback { looks } },
            }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_close.call(()), "Close" }
        }
    }
}

#[component]
fn ShowPlayback(looks: Vec<SceneLook>) -> Element {
    let playback = use_playback(&looks);
    let place = (playback.place)();
    let look = looks.get(place).cloned();
    let seconds = look.as_ref().map_or(1, |look| look.seconds);
    let length = (seconds * STEPS_IN_SECOND).max(1);
    let share = (playback.step)() * FULL / length;
    rsx! {
        div { class: "mx-auto flex w-full max-w-[calc(65dvh*9/16)] flex-col gap-3",
            ShowSceneSteps { count: playback.count, place, share }
            for look in look {
                ShowSceneFrame { key: "{place}", look, place, is_playing: (playback.is_playing)() }
            }
        }
        button { r#type: "button", class: "inline-flex h-14 w-full shrink-0 cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", onclick: move |_| playback.start(),
            if !(playback.is_playing)() { ShowIcon { name: IconName::Play } }
            "{playback.get_label()}"
        }
    }
}

#[component]
fn ShowSceneSteps(count: usize, place: usize, share: u32) -> Element {
    rsx! {
        div { class: "flex gap-1", role: "img", aria_label: "Scene {place + 1} of {count}",
            for index in 0..count {
                {
                    let width = match index.cmp(&place) {
                        std::cmp::Ordering::Less => FULL,
                        std::cmp::Ordering::Equal => share.min(FULL),
                        std::cmp::Ordering::Greater => 0,
                    };
                    rsx! {
                        div { key: "{index}", class: "h-1 flex-1 overflow-hidden rounded-full bg-foreground/25",
                            div { class: "h-full bg-foreground", style: "width: {width}%" }
                        }
                    }
                }
            }
        }
    }
}
