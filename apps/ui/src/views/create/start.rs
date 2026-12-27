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
use crate::api::session::Session;
use crate::browser::move_to_field;
use crate::browser::wait_for_tab;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::article::format_article_label;
use crate::views::create::left_team::find_left_team;
use crate::views::create::post_words::format_allowance;
use crate::views::create::post_words::format_priced_label;
use crate::views::create::request::build_shown_request;
use crate::views::create::request::find_idea_problem;
use crate::views::create::request::find_problem_field;
use crate::views::create::request::find_start_problem;
use crate::views::create::stored_draft::use_draft_store;
use crate::views::create::team_key::use_team_key;
use crate::views::create::write_stop::has_stop;
use crate::views::plan::find_owner_stop;
use crate::views::plan::is_plan_empty;
use crate::views::plan::FoundIdea;
use crate::views::plan::ShowAskCard;

pub const AREA: &str =
    "min-h-28 w-full rounded-lg border border-foreground/40 bg-card px-4 py-3 text-base text-foreground \
    outline-none placeholder:text-muted-foreground focus:border-primary";

async fn is_out_of_credits(is_large: bool) -> bool {
    let plan = load_credits().await;
    plan.is_ok_and(|plan| plan.can_pay && (is_large || is_plan_empty(&plan)))
}

pub async fn start_post(request: &PostRequest) -> Result<Option<Post>, ApiError> {
    match create_post(request).await {
        Err(error)
            if error.is_quota()
                && is_out_of_credits(request.is_article || request.has_cards).await =>
        {
            Ok(None)
        }
        answer => answer.map(Some),
    }
}

async fn start_own_post(session: Session, request: &PostRequest) -> Result<Option<Post>, Problem> {
    match start_post(request).await {
        Ok(post) => Ok(post),
        Err(error) => Err(find_left_team(session)
            .await
            .unwrap_or_else(|| error.into())),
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
    let session = use_session();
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
            let Some(post) = start_own_post(session, &request).await? else {
                pages.push(Route::EmptyCredits {
                    posts: 0,
                    post: String::new(),
                });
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
    #[props(default = "What do you want to say?")] label: &'static str,
) -> Element {
    let example = own.read().as_ref().map(|own| own.subject.example.clone());
    let has_question = draft.read().question_id.is_some();
    let example = example.filter(|_| !has_question).unwrap_or_default();
    let idea = draft.read().idea.clone().unwrap_or_default();
    rsx! {
        div { class: "space-y-2",
            label { r#for: "idea", class: "block text-base font-semibold text-foreground", "{label}" }
            if let Some(help) = help {
                p { id: "idea-help", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
            }
            textarea { id: "idea", aria_describedby: help.map(|_| "idea-help"), class: AREA, maxlength: 300, placeholder: "{example}", value: "{idea}",
                oninput: move |event| draft.write().idea = Some(event.value()) }
        }
    }
}

pub fn use_allowance() -> Option<Allowance> {
    let team = use_team_key();
    let mut allowance = use_api(move || {
        team();
        async { fetch_json::<Allowance>("/posts/allowance").await }
    });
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
    #[props(default)] is_article: bool,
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
    let label = if is_article {
        format_article_label("Write my article", allowance.as_ref())
    } else {
        format_priced_label("Write my post", allowance.as_ref())
    };
    rsx! {
        div { class: main_class,
            ShowProblemBox { attempt }
            ShowSubmitButton { label, is_running: attempt.is_running(), is_stopped }
        }
        p { class: "min-h-6 text-center text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
    }
}
