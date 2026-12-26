use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::views::create::writer_closed::ShowWriterClosed;

use crate::api::own_types::OwnProducts;
use crate::api::post_types::PostRequest;
use crate::api::result_types::PostOpening;
use crate::api::session::use_session;
use crate::layout::ShowAccountButton;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::create::post_rows::ShowPostRows;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::saved_ads::ShowSavedAdsLink;
use crate::views::create::start::use_allowance;
use crate::views::create::start::use_idea_reader;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::create::write_stop::is_plan_over;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::list_query::ListQuery;
use crate::views::plan::ShowCreateEnd;

const TITLE: &str = "text-3xl font-bold tracking-tight text-foreground";

pub fn build_start_route(opening: Option<PostOpening>) -> Route {
    opening.map_or(Route::Create {}, |opening| Route::StartPost {
        opening: opening.get_key().to_string(),
    })
}

pub fn format_opening_line(opening: PostOpening) -> &'static str {
    match opening {
        PostOpening::Question => "This post starts with a question",
        PostOpening::Number => "This post starts with a number",
        PostOpening::Plain => "This post starts with no question and no number",
    }
}

#[component]
pub fn ShowCreate() -> Element {
    if !use_public_settings().is_writer_open {
        return rsx! { ShowWriterClosed { title: "Create" } };
    }
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8",
            div { class: "flex items-center justify-between gap-4",
                h1 { class: TITLE, "Create" }
                ShowAccountButton {}
            }
            ShowCreateForm {}
            ShowPostRows {}
        }
    }
}

#[component]
pub fn ShowStartPost(opening: String) -> Element {
    let opening = PostOpening::find(&opening);
    let list = ListQuery::default();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Results { list }, label: "Results" }
            div { class: "flex flex-col gap-1",
                h1 { class: TITLE, "Create" }
                if let Some(opening) = opening {
                    p { class: "text-base leading-6 text-muted-foreground", "{format_opening_line(opening)}" }
                }
            }
            ShowCreateForm { opening }
        }
    }
}

#[component]
fn ShowCreateForm(opening: Option<PostOpening>) -> Element {
    let draft = use_signal(|| PostRequest {
        opening,
        ..PostRequest::default()
    });
    let own = use_own_products(None, draft);
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let session = use_session();
    if is_plan_over(session.find_plan_end(), allowance.as_ref()) {
        return rsx! { ShowCreateEnd {} };
    }
    if session.is_brand_waiting() {
        return rsx! {};
    }
    let is_bare = own.read().as_ref().is_some_and(OwnProducts::is_bare);
    let help = opening.map(|_| "You can leave it empty");
    rsx! {
        ShowWriteStop { allowance: allowance.clone() }
        form { class: "flex flex-col gap-4", novalidate: true, onsubmit: start,
            ShowIdeaField { draft, own, help }
            match own() {
                None => rsx! { div { class: "skeleton h-18 rounded-lg" } },
                Some(own) => rsx! { ShowProductChoice { own, draft, is_plain: true } },
            }
            if is_bare {
                ShowActionBar {
                    ShowWriteButton { attempt, allowance, on_read, main_class: MAIN_PART }
                }
            } else {
                ShowWriteButton { attempt, allowance, on_read }
            }
        }
        if opening.is_none() {
            ShowSavedAdsLink {}
        }
    }
}

#[cfg(test)]
#[path = "create_page_tests.rs"]
mod tests;
