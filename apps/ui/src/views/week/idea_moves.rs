use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::idea_calls::hide_idea;
use crate::api::idea_calls::restore_idea;
use crate::ui::icon::IconName;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::week::chosen::ChosenIdea;

pub type Ideas = Signal<Vec<ChosenIdea>>;

fn start_restore((mut ideas, place): (Ideas, usize), idea: ChosenIdea, toasts: Toasts) {
    spawn_forever(async move {
        if !idea.is_own() {
            if let Err(error) = restore_idea(&idea.key).await {
                return toasts.show(IconName::CircleAlert, error.to_string());
            }
        }
        if let Ok(mut ideas) = ideas.try_write() {
            let place = place.min(ideas.len());
            ideas.insert(place, idea);
        }
    });
}

pub fn start_remove(mut ideas: Ideas, idea: ChosenIdea, toasts: Toasts) {
    spawn_forever(async move {
        if !idea.is_own() {
            if let Err(error) = hide_idea(&idea.key).await {
                return toasts.show(IconName::CircleAlert, error.to_string());
            }
        }
        let place = ideas.peek().iter().position(|row| row.key == idea.key);
        ideas.write().retain(|row| row.key != idea.key);
        let place = place.unwrap_or_default();
        let undo = move || start_restore((ideas, place), idea.clone(), toasts);
        toasts.show_action("Idea removed", ToastAction::build("Undo", undo));
    });
}

pub fn save_idea(mut ideas: Ideas, idea: ChosenIdea) {
    let mut rows = ideas.write();
    match rows.iter_mut().find(|row| row.key == idea.key) {
        Some(row) => *row = idea,
        None => rows.push(idea),
    }
}
