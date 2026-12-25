use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::connection::wait_for_connection;
use crate::api::post_types::ClaimRequest;
use crate::api::video_calls::load_post_words;
use crate::api::video_calls::save_own_words;
use crate::api::video_calls::save_scenes;
use crate::api::video_calls::save_video_claim;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::ui::late_state::save_state;
use crate::views::video::scene_words::merge_scenes;

#[derive(Clone)]
pub enum SceneTask {
    Save(Vec<Scene>),
    Check(ClaimRequest),
    LoadWords(Rc<dyn Fn()>),
    SaveWords,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    Typing,
    Saving,
}

#[derive(Clone, Copy)]
pub struct SceneSignals {
    pub video: Signal<PostVideo>,
    pub scenes: Signal<Vec<Scene>>,
    pub problem: Signal<Option<String>>,
    pub state: Signal<SaveState>,
}

pub struct SceneSaver {
    post_id: String,
    version: Cell<u32>,
    is_busy: Cell<bool>,
    known_at: RefCell<String>,
    latest: RefCell<Vec<Scene>>,
    tasks: RefCell<Vec<SceneTask>>,
}

impl SceneSaver {
    pub fn build(video: &PostVideo) -> Rc<Self> {
        Rc::new(Self {
            post_id: video.post_id.clone(),
            version: Cell::new(0),
            is_busy: Cell::new(false),
            known_at: RefCell::new(video.updated_at.clone()),
            latest: RefCell::new(video.scenes.clone()),
            tasks: RefCell::default(),
        })
    }

    pub fn add_change(&self) -> u32 {
        self.version.set(self.version.get() + 1);
        self.version.get()
    }

    pub fn is_latest(&self, version: u32) -> bool {
        self.version.get() == version
    }

    pub fn get_latest(&self) -> Vec<Scene> {
        self.latest.borrow().clone()
    }

    fn take_task(&self) -> Option<SceneTask> {
        let mut tasks = self.tasks.borrow_mut();
        (!tasks.is_empty()).then(|| tasks.remove(0))
    }

    async fn send(&self, task: &SceneTask) -> Result<PostVideo, ApiError> {
        loop {
            let known_at = self.known_at.borrow().clone();
            let answer = match task {
                SceneTask::Save(scenes) => save_scenes(&self.post_id, scenes, &known_at).await,
                SceneTask::LoadWords(_) => load_post_words(&self.post_id).await,
                SceneTask::SaveWords => save_own_words(&self.post_id).await,
                SceneTask::Check(request) => save_video_claim(&self.post_id, request).await,
            };
            match answer {
                Err(error) if error.find_loss().is_some() => wait_for_connection().await,
                answer => return answer,
            }
        }
    }

    async fn load_newest(&self, error: &ApiError, signals: SceneSignals) {
        self.tasks.borrow_mut().clear();
        let path = format!("/posts/{}/video", self.post_id);
        let found = fetch_json::<PostVideo>(&path).await;
        if let Ok(video) = &found {
            self.known_at.borrow_mut().clone_from(&video.updated_at);
            self.latest.borrow_mut().clone_from(&video.scenes);
        }
        show_answer(found, signals);
        save_state(signals.problem, Some(error.to_string()));
    }

    fn add_task(&self, task: SceneTask) {
        let mut tasks = self.tasks.borrow_mut();
        if let SceneTask::Save(scenes) = &task {
            tasks.retain(|old| !matches!(old, SceneTask::Save(_)));
            self.latest.borrow_mut().clone_from(scenes);
        }
        tasks.push(task);
    }

    pub fn start(self: Rc<Self>, task: SceneTask, signals: SceneSignals) {
        self.add_change();
        self.add_task(task);
        save_state(signals.state, SaveState::Saving);
        if self.is_busy.replace(true) {
            return;
        }
        spawn_forever(async move {
            while let Some(task) = self.take_task() {
                let version = self.version.get();
                let answer = self.send(&task).await;
                if let Ok(video) = &answer {
                    self.known_at.borrow_mut().clone_from(&video.updated_at);
                }
                if let (Ok(_), SceneTask::LoadWords(show_note)) = (&answer, &task) {
                    show_note();
                }
                match answer {
                    Err(error) if error.is_conflict() => {
                        self.load_newest(&error, signals).await;
                    }
                    answer if self.is_latest(version) => show_answer(answer, signals),
                    _ => {}
                }
            }
            self.is_busy.set(false);
            if signals
                .state
                .try_peek()
                .is_ok_and(|state| *state == SaveState::Saving)
            {
                save_state(signals.state, SaveState::Typing);
            }
        });
    }
}

fn show_answer(answer: Result<PostVideo, ApiError>, signals: SceneSignals) {
    match answer {
        Ok(video) => {
            let local = signals.scenes.try_peek().map(|scenes| scenes.clone());
            let scenes = merge_scenes(&local.unwrap_or_default(), &video.scenes);
            save_state(signals.scenes, scenes);
            save_state(signals.video, video);
            save_state(signals.state, SaveState::Saved);
        }
        Err(error) => {
            save_state(signals.problem, Some(error.to_string()));
            save_state(signals.state, SaveState::Typing);
        }
    }
}
