use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::move_types::MoveView;
use crate::api::move_types::MOVE_PATH;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::clock::load_clock;
use crate::route::Route;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::move_words::build_mail_link;
use crate::views::account::move_words::find_draft_link;
use crate::views::account::move_words::find_undated;
use crate::views::account::move_words::format_detail;
use crate::views::account::move_words::format_lost_work;
use crate::views::account::move_words::format_new_way;
use crate::views::account::move_words::format_undated;
use crate::views::account::move_words::list_move_rows;
use crate::views::account::move_words::MoveRow;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowSplashScreen;
use crate::views::safe_login::lost_step::ShowLostStep;
use crate::views::ShowDoor;

const TITLE: &str = "Your work is here";
const BUTTON: &str = "motion-press flex w-full items-center justify-center rounded-lg \
    text-base font-semibold";
const MAIN_LOOK: &str = "h-14 bg-primary text-primary-foreground hover:bg-primary/85";
const QUIET_LOOK: &str = "h-12 border border-border text-foreground hover:bg-muted";
const LINK: &str = "flex min-h-11 items-center text-base font-semibold text-foreground \
    hover:underline";
const QUIET_LINK: &str = "flex min-h-12 items-center justify-center text-base font-medium \
    text-muted-foreground hover:underline";

#[component]
pub fn ShowMoved() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { ShowSplashScreen {} },
        Visit::Visitor => rsx! { ShowDoor {} },
        Visit::Failed(error) => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        Visit::Person(_) => rsx! { ShowMovedWork {} },
    }
}

#[component]
fn ShowMovedWork() -> Element {
    use_future(load_clock);
    let session = use_session();
    let navigator = use_navigator();
    let answer = use_api(|| fetch_json::<MoveView>(MOVE_PATH));
    let found = answer.read().clone();
    let is_missing = matches!(&found, Some(Err(error)) if error.is_missing());
    let is_open = matches!(&found, Some(Ok(_)));
    use_effect(use_reactive!(|(is_missing, is_open)| {
        if is_missing {
            navigator.replace(Route::Dashboard {});
        }
        if is_open {
            spawn_forever(session.save_move_seen());
        }
    }));
    match found {
        Some(Ok(view)) => rsx! { ShowMoveNumbers { view } },
        Some(Err(error)) if !is_missing => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        _ => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowMoveNumbers(view: MoveView) -> Element {
    let mail_link = build_mail_link(&view);
    let posts = || Route::PostList {
        list: ListQuery::default(),
    };
    let undated = find_undated(&view).map_or_else(posts, |id| Route::PostPage { id });
    let rows = list_move_rows(&view);
    rsx! {
        ShowAccountFrame {
            title: TITLE,
            detail: format_detail(view.has_bill),
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: "{BUTTON} {QUIET_LOOK}", "Go to Home" }
                if let Some(link) = mail_link {
                    a { href: link, class: QUIET_LINK, "Something is missing" }
                }
            },
            if view.has_new_way {
                ShowNewWay { view: view.clone() }
            }
            ShowLostStep {}
            ShowMoveRows { rows }
            if let Some(line) = format_lost_work(&view) {
                p { class: "rounded-lg bg-muted p-5 text-base leading-6 text-foreground", "{line}" }
            }
            div { class: "flex flex-col gap-1",
                if let Some(line) = find_draft_link(view.after.drafts) {
                    Link { to: posts(), class: LINK, "{line}" }
                }
                if let Some(line) = format_undated(view.undated_drafts) {
                    Link { to: undated, class: LINK, "{line}" }
                }
            }
        }
    }
}

#[component]
fn ShowMoveRows(rows: Vec<MoveRow>) -> Element {
    rsx! {
        if !rows.is_empty() {
            dl { class: "flex flex-col divide-y divide-border",
                for (name , value) in rows {
                    div { key: "{name}", class: "flex items-center justify-between gap-4 py-4 text-base",
                        dt { class: "font-medium text-foreground", "{name}" }
                        dd { class: "text-right text-muted-foreground", "{value}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowNewWay(view: MoveView) -> Element {
    let line = format_new_way(&view);
    let next = view.next_post.map(|post| post.id);
    let (page, label) = match next {
        Some(id) => (Route::PhonePost { id }, "See my next post"),
        None => (Route::Publish {}, "Plan a post"),
    };
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold text-foreground", "You post from your phone now" }
                p { class: "text-base leading-6 text-foreground/85", "{line}" }
            }
            Link { to: page, class: "{BUTTON} {MAIN_LOOK}", "{label}" }
        }
    }
}
