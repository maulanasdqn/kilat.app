use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::credit_calls::load_credits;
use crate::api::own_types::OwnProducts;
use crate::api::post_calls::create_post;
use crate::api::post_types::Allowance;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::move_to_field;
use crate::browser::wait_for_tab;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::post_rows::ShowPostRows;
use crate::views::create::post_words::format_allowance;
use crate::views::create::post_words::format_priced_label;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::request::build_shown_request;
use crate::views::create::request::find_idea_problem;
use crate::views::create::request::find_problem_field;
use crate::views::create::request::find_start_problem;
use crate::views::create::saved_ads::ShowSavedAdsLink;
use crate::views::create::stored_draft::use_draft_store;
use crate::views::create::write_stop::has_stop;
use crate::views::create::write_stop::is_plan_over;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::plan::find_owner_stop;
use crate::views::plan::is_plan_empty;
use crate::views::plan::FoundIdea;
use crate::views::plan::ShowAskCard;
use crate::views::plan::ShowCreateEnd;

pub const AREA: &str =
    "min-h-28 w-full rounded-lg border border-foreground/40 bg-card px-4 py-3 text-base text-foreground \
    outline-none placeholder:text-muted-foreground focus:border-primary";

async fn is_out_of_credits() -> bool {
    let plan = load_credits().await;
    plan.is_ok_and(|plan| plan.can_pay && is_plan_empty(&plan))
}

pub async fn start_post(request: &PostRequest) -> Result<Option<Post>, ApiError> {
    match create_post(request).await {
        Err(error) if error.is_quota() && is_out_of_credits().await => Ok(None),
        answer => answer.map(Some),
    }
}

pub fn use_idea_reader(
    draft: Signal<PostRequest>,
    own: Signal<Option<OwnProducts>>,
) -> Callback<(), FoundIdea> {
    use_callback(move |()| {
        let request = build_shown_request(&draft.peek(), own.peek().as_ref());
        find_idea_problem(&request).map_or(Ok(request), Err)
    })
}

pub fn use_post_start(
    draft: Signal<PostRequest>,
    own: Signal<Option<OwnProducts>>,
) -> (Attempt, EventHandler<FormEvent>) {
    let attempt = use_attempt();
    use_effect(move || {
        let _ = draft.read();
        attempt.close_problem();
    });
    let store = use_draft_store(draft);
    let pages = navigator();
    let start = use_callback(move |event: FormEvent| {
        event.prevent_default();
        let request = build_shown_request(&draft.peek(), own.peek().as_ref());
        let problem = find_start_problem(&request, own.peek().as_ref());
        let field = find_problem_field(&request);
        attempt.start(async move {
            if let Some(problem) = problem {
                move_to_field(field);
                return Err(problem);
            }
            let Some(post) = start_post(&request).await? else {
                pages.push(Route::EmptyCredits {});
                return Ok(());
            };
            store.save_post_id(&draft.peek(), &post.id);
            pages.push(Route::PostPage { id: post.id });
            Ok(())
        });
    });
    (attempt, start)
}

#[component]
pub fn ShowIdeaField(
    draft: Signal<PostRequest>,
    own: Signal<Option<OwnProducts>>,
    #[props(default)] help: Option<&'static str>,
) -> Element {
    let example = own.read().as_ref().map(|own| own.subject.example.clone());
    let example = example.unwrap_or_default();
    let idea = draft.read().idea.clone().unwrap_or_default();
    rsx! {
        div { class: "space-y-2",
            label { r#for: "idea", class: "block text-base font-semibold text-foreground", "What do you want to say?" }
            if let Some(help) = help {
                p { id: "idea-help", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
            }
            textarea { id: "idea", aria_describedby: help.map(|_| "idea-help"), class: AREA, maxlength: 300, placeholder: "{example}", value: "{idea}",
                oninput: move |event| draft.write().idea = Some(event.value()) }
        }
    }
}

pub fn use_allowance() -> Option<Allowance> {
    let mut allowance = use_api(|| async { fetch_json::<Allowance>("/posts/allowance").await });
    use_future(move || async move {
        loop {
            wait_for_tab().await;
            allowance.restart();
        }
    });
    let answer = allowance.read();
    answer.as_ref()?.as_ref().ok().cloned()
}

#[component]
pub fn ShowWriteButton(
    attempt: Attempt,
    allowance: Option<Allowance>,
    on_read: Callback<(), FoundIdea>,
    #[props(default = "contents")] main_class: &'static str,
) -> Element {
    let session = use_session();
    if session.is_brand_waiting() {
        return rsx! {};
    }
    let is_owner = session.can_choose_plan();
    if let Some(credits) = find_owner_stop(allowance.as_ref(), is_owner) {
        return rsx! {
            ShowAskCard { credits, on_read }
        };
    }
    let is_stopped = has_stop(allowance.as_ref());
    let line = allowance.as_ref().map(format_allowance);
    let line = line.unwrap_or_default();
    let label = format_priced_label("Write my post", allowance.as_ref());
    rsx! {
        div { class: main_class,
            ShowProblemBox { attempt }
            ShowSubmitButton { label, is_running: attempt.is_running(), is_stopped }
        }
        p { class: "min-h-6 text-center text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
    }
}

#[component]
pub fn ShowCreate() -> Element {
    let draft = use_signal(PostRequest::default);
    let own = use_own_products(None, draft);
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let is_bare = own.read().as_ref().is_some_and(OwnProducts::is_bare);
    let is_waiting = use_session().is_brand_waiting();
    let is_over = is_plan_over(use_session().find_plan_end(), allowance.as_ref());
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Create" }
            if is_over {
                ShowCreateEnd {}
            } else if !is_waiting {
                ShowWriteStop { allowance: allowance.clone() }
                form { class: "flex flex-col gap-4", novalidate: true, onsubmit: start,
                    ShowIdeaField { draft, own }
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
                ShowSavedAdsLink {}
            }
            ShowPostRows {}
        }
    }
}
