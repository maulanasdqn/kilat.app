use dioxus::prelude::*;

use crate::api::answer_news::PastAnswer;
use crate::api::post_way::use_post_way;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::yes_calls::load_asked;
use crate::api::yes_calls::AskedPost;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::TITLE;
use crate::views::yes::end::ShowAskedEnd;
use crate::views::yes::past::use_past_step;
use crate::views::yes::past::ShowPastAnswer;
use crate::views::yes::reader::show_title;
use crate::views::yes::reader::ShowAskedPost;
use crate::views::yes::words::format_yes_end;
use crate::views::yes::words::format_yes_line;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskedStep {
    Given,
    Sent,
    Later,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LastStep {
    pub row: AskedPost,
    pub step: AskedStep,
}

impl LastStep {
    fn format_end(&self) -> Option<String> {
        let line = format_yes_end(&self.row);
        (self.step == AskedStep::Given).then_some(line)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AskedTurn {
    pub given: usize,
    pub asked: usize,
    pub later: usize,
    pub seen: Vec<String>,
    pub last: Option<LastStep>,
    pub past: Option<PastAnswer>,
}

impl AskedTurn {
    pub fn add_step(&mut self, row: AskedPost, step: AskedStep) {
        if step == AskedStep::Given {
            self.given += 1;
        } else {
            self.asked += 1;
        }
        self.later += usize::from(step == AskedStep::Later);
        self.seen.push(row.post.id.clone());
        self.last = Some(LastStep { row, step });
    }

    pub fn find_open(&self, posts: Vec<AskedPost>) -> Option<AskedPost> {
        let mut posts = posts.into_iter();
        posts.find(|row| !self.seen.contains(&row.post.id))
    }

    pub fn find_past(&self, count: usize) -> Option<(PastAnswer, usize)> {
        let past = self.past.clone()?;
        Some((past, count - self.seen.len()))
    }

    pub fn add_past(&mut self, past: PastAnswer) {
        self.asked += 1;
        self.seen.push(past.row.post.id.clone());
        self.last = None;
        self.past = Some(past);
    }

    pub fn delete_last(&mut self, id: &str) {
        self.given = self.given.saturating_sub(1);
        self.seen.retain(|seen| seen != id);
        self.last = None;
    }
}

#[component]
pub fn ShowAskedPosts() -> Element {
    let answer = use_api(load_asked);
    let found = answer.read().clone();
    let is_owner = use_session().is_owner();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-5",
            match found {
                _ if !is_owner => rsx! { ShowOwnerOnly {} },
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(found)) => rsx! { ShowAskedTurn { posts: found.list_own_asks() } },
            }
        }
    }
}

#[component]
fn ShowAskedTurn(posts: Vec<AskedPost>) -> Element {
    let mut turn = use_signal(AskedTurn::default);
    let attempt = use_attempt();
    let way = use_post_way();
    let count = posts.len();
    let shown = turn.read().find_open(posts);
    let shown: Vec<AskedPost> = shown.into_iter().collect();
    let on_step = use_callback(move |(row, step): (AskedPost, AskedStep)| {
        turn.write().add_step(row, step);
        show_title();
    });
    let on_past = use_past_step(turn);
    let undo = use_callback(move |id: String| {
        let way = way.clone();
        attempt.start(async move {
            way.delete_yes(&id).await?;
            turn.write().delete_last(&id);
            show_title();
            Ok(())
        });
    });
    if let Some((past, left)) = turn.read().find_past(count) {
        return rsx! { ShowPastAnswer { past, left, turn } };
    }
    let last = turn.read().last.clone();
    let place = format!("Post {} of {count}", turn.read().seen.len() + 1);
    rsx! {
        if shown.is_empty() {
            ShowAskedEnd { given: turn.read().given, asked: turn.read().asked, line: last.as_ref().and_then(LastStep::format_end),
                ShowLastStep { last: last.clone(), attempt, on_undo: undo }
            }
        }
        for row in shown {
            ShowAskedPost { key: "{row.post.id}", row, place: place.clone(), on_step, on_past,
                ShowLastStep { last: last.clone(), attempt, on_undo: undo }
            }
        }
    }
}

#[component]
fn ShowLastStep(last: Option<LastStep>, attempt: Attempt, on_undo: Callback<String>) -> Element {
    let Some(last) = last.filter(|last| last.step != AskedStep::Later) else {
        return rsx! {};
    };
    let id = last.row.post.id.clone();
    let is_given = last.step == AskedStep::Given;
    let line = if is_given {
        format_yes_line(&last.row.post)
    } else {
        "Your note is on its way".to_string()
    };
    rsx! {
        div { class: "-my-2 flex items-center justify-between gap-4",
            p { role: "status", class: "min-w-0 text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
            if is_given {
                button { r#type: "button", class: "-mr-3 min-h-11 shrink-0 cursor-pointer px-3 text-base font-semibold text-foreground hover:underline disabled:opacity-60", disabled: attempt.is_running(), onclick: move |_| on_undo.call(id.clone()), "Take back my yes" }
            }
        }
        ShowProblemBox { attempt }
    }
}

#[component]
fn ShowOwnerOnly() -> Element {
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        h1 { class: TITLE, "Only the owner says yes" }
        p { class: "text-base leading-6 text-muted-foreground", "Your week shows the posts that wait" }
    }
}
