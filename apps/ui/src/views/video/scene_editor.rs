use std::rc::Rc;

use dioxus::prelude::*;

use crate::api::post_types::ClaimRequest;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::browser::wait_for_millis;
use crate::ui::late_state::save_state;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::video::scene_saver::SaveState;
use crate::views::video::scene_saver::SceneSaver;
use crate::views::video::scene_saver::SceneSignals;
use crate::views::video::scene_saver::SceneTask;
use crate::views::video::scene_words::build_next_scene;
use crate::views::video::scene_words::find_scene_problem;
use crate::views::video::scene_words::move_scene;
use crate::views::video::scene_words::restore_scene;
use crate::views::video::scene_words::set_scene_picture;
use crate::views::video::scene_words::SceneMove;

const NEW_WORDS: &str = "The video has the words of your post now";
const TYPING_MILLIS: u32 = 1_000;

#[derive(Clone, Copy, PartialEq)]
pub struct SceneEditor {
    pub video: Signal<PostVideo>,
    pub scenes: Signal<Vec<Scene>>,
    pub open: Signal<Option<usize>>,
    pub problem: Signal<Option<String>>,
    pub state: Signal<SaveState>,
    saver: CopyValue<Rc<SceneSaver>>,
}

pub fn use_scene_editor(video: PostVideo) -> SceneEditor {
    let saver = use_hook(|| CopyValue::new(SceneSaver::build(&video)));
    let scenes = video.scenes.clone();
    SceneEditor {
        video: use_signal(move || video),
        scenes: use_signal(move || scenes),
        open: use_signal(|| None),
        problem: use_signal(|| None),
        state: use_signal(|| SaveState::Saved),
        saver,
    }
}

impl SceneEditor {
    fn get_signals(self) -> SceneSignals {
        SceneSignals {
            video: self.video,
            scenes: self.scenes,
            problem: self.problem,
            state: self.state,
        }
    }

    pub fn set_words(mut self, place: usize, words: String) {
        let version = self.saver.read().add_change();
        self.state.set(SaveState::Typing);
        if let Some(scene) = self.scenes.write().get_mut(place) {
            scene.words = words;
        }
        spawn(async move {
            wait_for_millis(TYPING_MILLIS).await;
            let is_latest = self.saver.read().is_latest(version);
            if is_latest && find_scene_problem(&self.scenes.peek()).is_none() {
                self.save();
            }
        });
    }

    pub fn close(mut self, place: usize) {
        self.open.set(None);
        let is_empty = self.scenes.peek().get(place).is_some_and(Scene::is_empty);
        if is_empty && self.scenes.peek().len() > 1 {
            self.scenes.write().remove(place);
            self.save();
        }
    }

    pub fn set_picture(mut self, place: usize, image_key: &str) {
        set_scene_picture(&mut self.scenes.write(), place, image_key);
        self.save();
    }

    pub fn move_to(mut self, place: usize, way: SceneMove) {
        let other = move_scene(&mut self.scenes.write(), place, way);
        self.open.set(Some(other));
        self.save();
    }

    pub fn add(mut self) {
        self.saver.read().add_change();
        let next = build_next_scene(&self.scenes.peek());
        let place = self.scenes.peek().len();
        self.scenes.write().push(next);
        self.open.set(Some(place));
    }

    fn build_undo(self, restore: impl Fn(&mut Vec<Scene>) + 'static) -> ToastAction {
        let (saver, signals) = (self.saver.read().clone(), self.get_signals());
        ToastAction::build("Undo", move || {
            let open = signals.scenes.try_peek().map(|scenes| scenes.clone());
            let mut scenes = open.unwrap_or_else(|_| saver.get_latest());
            restore(&mut scenes);
            save_state(signals.scenes, scenes.clone());
            saver.clone().start(SceneTask::Save(scenes), signals);
        })
    }

    pub fn delete(mut self, place: usize, toasts: Toasts) {
        let scene = self.scenes.write().remove(place);
        self.open.set(None);
        self.save();
        if scene.is_empty() {
            return;
        }
        let max = self.video.peek().max_scenes;
        let undo = self.build_undo(move |scenes| {
            restore_scene(scenes, (place, scene.clone()), max);
        });
        toasts.show_action("The scene is gone", undo);
    }

    pub fn save(mut self) {
        self.saver.read().add_change();
        let found = find_scene_problem(&self.scenes.peek());
        self.problem.set(found.map(str::to_string));
        if found.is_none() {
            let task = SceneTask::Save(self.scenes.peek().clone());
            self.saver.read().clone().start(task, self.get_signals());
        }
    }

    pub fn save_own_words(mut self) {
        self.problem.set(None);
        let task = SceneTask::SaveWords;
        self.saver.read().clone().start(task, self.get_signals());
    }

    pub fn load_post_words(mut self, toasts: Toasts) {
        self.problem.set(None);
        self.open.set(None);
        let old = self.scenes.peek().clone();
        let undo = self.build_undo(move |scenes| scenes.clone_from(&old));
        let task = SceneTask::LoadWords(Rc::new(move || {
            toasts.show_action(NEW_WORDS, undo.clone());
        }));
        self.saver.read().clone().start(task, self.get_signals());
    }

    pub fn save_claim(mut self, request: ClaimRequest) {
        self.problem.set(None);
        let task = SceneTask::Check(request);
        self.saver.read().clone().start(task, self.get_signals());
    }
}
