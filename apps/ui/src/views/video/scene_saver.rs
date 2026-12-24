use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::connection::wait_for_connection;
use crate::api::post_types::ClaimRequest;
use crate::api::video_calls::save_scenes;
use crate::api::video_calls::save_video_claim;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::ui::late_state::save_state;

#[derive(Clone)]
pub enum SceneTask {
    Save(Vec<Scene>),
    Check(ClaimRequest),
}

#[derive(Clone, Copy)]
pub struct SceneSignals {
    pub video: Signal<PostVideo>,
    pub scenes: Signal<Vec<Scene>>,
    pub problem: Signal<Option<String>>,
    pub is_saving: Signal<bool>,
}

pub struct SceneSaver {
    post_id: String,
    version: Cell<u32>,
    is_busy: Cell<bool>,
    tasks: RefCell<Vec<SceneTask>>,
}

impl SceneSaver {
    pub fn build(post_id: String) -> Rc<Self> {
        Rc::new(Self {
            post_id,
            version: Cell::new(0),
            is_busy: Cell::new(false),
            tasks: RefCell::default(),
        })
    }

    pub fn add_change(&self) {
        self.version.set(self.version.get() + 1);
    }

    fn take_task(&self) -> Option<SceneTask> {
        let mut tasks = self.tasks.borrow_mut();
        (!tasks.is_empty()).then(|| tasks.remove(0))
    }

    async fn send(&self, task: &SceneTask) -> Result<PostVideo, ApiError> {
        loop {
            let answer = match task {
                SceneTask::Save(scenes) => save_scenes(&self.post_id, scenes).await,
                SceneTask::Check(request) => save_video_claim(&self.post_id, request).await,
            };
            match answer {
                Err(error) if error.find_loss().is_some() => wait_for_connection().await,
                answer => return answer,
            }
        }
    }

    pub fn start(self: Rc<Self>, task: SceneTask, signals: SceneSignals) {
        self.add_change();
        {
            let mut tasks = self.tasks.borrow_mut();
            if matches!(task, SceneTask::Save(_)) {
                tasks.retain(|old| !matches!(old, SceneTask::Save(_)));
            }
            tasks.push(task);
        }
        if self.is_busy.replace(true) {
            return;
        }
        save_state(signals.is_saving, true);
        spawn_forever(async move {
            while let Some(task) = self.take_task() {
                let version = self.version.get();
                let answer = self.send(&task).await;
                if version == self.version.get() {
                    show_answer(answer, signals);
                }
            }
            self.is_busy.set(false);
            save_state(signals.is_saving, false);
        });
    }
}

fn show_answer(answer: Result<PostVideo, ApiError>, signals: SceneSignals) {
    match answer {
        Ok(video) => {
            save_state(signals.scenes, video.scenes.clone());
            save_state(signals.video, video);
        }
        Err(error) => {
            save_state(signals.problem, Some(error.to_string()));
        }
    }
}
