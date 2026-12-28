use dioxus::prelude::*;

use crate::api::card_work::load_work;
use crate::api::card_work::move_issue;
use crate::api::card_work::save_card_day;
use crate::api::card_work::ProjectWork;
use crate::api::card_work::WorkCard;
use crate::api::card_work::WorkNews;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::browser::wait_for_return;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::waiting::finished::ShowAfterDone;
use crate::views::waiting::home_work::HomeWork;
use crate::views::waiting::next_day::move_focus_later;
use crate::views::waiting::work_emails::ShowWorkEmails;
use crate::views::waiting::work_words::build_card_route;
use crate::views::waiting::work_words::format_late;
use crate::views::waiting::work_words::format_news_line;
use crate::views::waiting::work_words::format_news_title;
use crate::views::waiting::work_words::get_due_title;

const WORK_ID: &str = "work-title";
const HOME_CARDS: usize = 3;
const HOME_NEWS: usize = 2;
const TITLE: &str = "text-xl font-bold leading-7 text-foreground";
const DONE: &str = "h-11 shrink-0 cursor-pointer rounded-lg border border-foreground/30 px-4 \
    text-base font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed \
    disabled:opacity-60";
const LINK: &str = "inline-flex min-h-11 shrink-0 items-center self-start text-base font-semibold \
    text-foreground underline-offset-4 hover:underline";

pub type WorkAnswer = Resource<Result<ProjectWork, ApiError>>;

pub fn use_work() -> WorkAnswer {
    let mut answer = use_api(load_work);
    use_future(move || async move {
        loop {
            wait_for_return().await;
            answer.restart();
        }
    });
    answer
}

#[component]
pub fn ShowHomeCards(mut work: Signal<HomeWork>) -> Element {
    let answer = use_work();
    let found = match &*answer.read() {
        Some(Ok(found)) => found.clone(),
        _ => ProjectWork::default(),
    };
    let has_cards = !found.is_empty();
    use_effect(use_reactive!(|has_cards| {
        if has_cards && !work.peek().has_cards {
            work.write().has_cards = true;
        }
    }));
    let has_more = found.cards.len() > HOME_CARDS || found.news.len() > HOME_NEWS;
    let shown = ProjectWork {
        cards: found.cards.into_iter().take(HOME_CARDS).collect(),
        news: found.news.into_iter().take(HOME_NEWS).collect(),
        emails: found.emails,
    };
    rsx! {
        div { class: "mt-6 flex flex-col gap-6 empty:hidden",
            ShowWork { work: shown, answer }
            if has_more {
                Link { to: Route::Waiting {}, class: LINK, "See all of your work" }
            }
        }
    }
}

#[component]
pub fn ShowWork(work: ProjectWork, mut answer: WorkAnswer) -> Element {
    let mut done = use_signal(|| None::<WorkCard>);
    let title = get_due_title(&work.cards);
    let next = done();
    let has_cards = !work.cards.is_empty();
    rsx! {
        if next.is_some() || has_cards {
            section { class: "flex flex-col gap-2", aria_label: "{title}",
                if has_cards {
                    h2 { id: WORK_ID, tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
                }
                if let Some(card) = next {
                    ShowAfterDone { key: "{card.id}", card, on_close: move |()| {
                        done.set(None);
                        answer.restart();
                        move_focus_later(WORK_ID);
                    } }
                }
                div { class: "flex flex-col",
                    for card in work.cards {
                        ShowDueCard { key: "{card.id}", card, on_done: move |card| {
                            done.set(Some(card));
                            answer.restart();
                        } }
                    }
                }
            }
        }
        ShowWorkEmails { emails: work.emails }
        if !work.news.is_empty() {
            ShowNewsList { news: work.news }
        }
    }
}

#[component]
fn ShowNewsList(news: Vec<WorkNews>) -> Element {
    rsx! {
        section { class: "flex flex-col gap-2", aria_label: "From your team",
            h2 { class: TITLE, "From your team" }
            div { class: "flex flex-col",
                for news in news {
                    ShowTeamNews { key: "{news.card_id}{news.created_at}", news }
                }
            }
        }
    }
}

#[component]
fn ShowDueCard(card: WorkCard, on_done: EventHandler<WorkCard>) -> Element {
    let attempt = use_attempt();
    let to = build_card_route(&card.project_id, card.number);
    let late = format_late(card.days_late);
    let owned = card.clone();
    let finish = move |_| {
        let card = owned.clone();
        attempt.start(async move {
            match &card.done_status_id {
                Some(done) => move_issue(&card, done).await?,
                None => save_card_day(&card, None).await?,
            };
            on_done.call(card);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2 border-b border-border py-3 last:border-b-0",
            div { class: "flex items-center gap-4",
                Link { to, class: "group flex min-w-0 flex-1 flex-col gap-0.5 rounded-md [overflow-wrap:anywhere]",
                    span { class: "text-base font-semibold leading-6 text-foreground underline-offset-4 group-hover:underline", "{card.title}" }
                    span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{card.detail}" }
                    if let Some(late) = late {
                        span { class: "text-[0.9375rem] font-semibold leading-[1.375rem] text-destructive", "{late}" }
                    }
                }
                button { r#type: "button", class: DONE, disabled: attempt.is_running(), onclick: finish,
                    "Done"
                    span { class: "sr-only", ". {card.title}" }
                }
            }
            ShowProblemBox { attempt }
        }
    }
}

#[component]
fn ShowTeamNews(news: WorkNews) -> Element {
    let to = build_card_route(&news.project_id, news.number);
    let first = news.from.as_deref().and_then(|from| from.chars().next());
    let letter = first.map(String::from).unwrap_or_default();
    rsx! {
        Link { to, class: "group flex items-center gap-3 border-b border-border py-3 last:border-b-0",
            span { class: "grid size-8 shrink-0 place-items-center self-start rounded-full bg-foreground/20 text-sm font-bold uppercase text-foreground", aria_hidden: true, "{letter}" }
            span { class: "flex min-w-0 flex-1 flex-col gap-0.5 [overflow-wrap:anywhere]",
                span { class: "text-base font-semibold leading-6 text-foreground underline-offset-4 group-hover:underline", "{format_news_title(&news)}" }
                if !news.text.is_empty() {
                    span { class: "line-clamp-3 text-base leading-6 text-foreground", "“{news.text}”" }
                }
                span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_news_line(&news)}" }
            }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0 text-muted-foreground" }
        }
    }
}
