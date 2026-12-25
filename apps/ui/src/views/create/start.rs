use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::credit_calls::load_credits;
use crate::api::post_calls::create_post;
use crate::api::post_types::Allowance;
use crate::api::post_types::OwnProducts;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::wait_for_tab;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::post_rows::ShowPostRows;
use crate::views::create::post_words::format_allowance;
use crate::views::create::post_words::format_priced_label;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowProductChoice;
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

pub fn find_idea_problem(draft: &PostRequest) -> Option<Problem> {
    let idea = draft.idea.as_deref().unwrap_or_default();
    let is_empty = idea.trim().is_empty() && draft.ad_id.is_none();
    is_empty.then(|| Problem::build("Write what you want to say", ""))
}

pub fn has_own_product(draft: &PostRequest) -> bool {
    let text = draft.product_text.as_deref().unwrap_or_default();
    draft.image_key.is_some() && !text.trim().is_empty()
}

pub fn find_start_problem(draft: &PostRequest, own: Option<&OwnProducts>) -> Option<Problem> {
    if let Some(problem) = find_idea_problem(draft) {
        return Some(problem);
    }
    let has_product = own.is_none_or(|own| own.is_reading || !own.products.is_empty());
    if has_product || has_own_product(draft) {
        return None;
    }
    let detail = "kilat has no product from your shop to use.";
    Some(Problem::build(
        "Add a picture and one sentence about your product",
        detail,
    ))
}

pub fn build_shown_request(draft: &PostRequest, own: Option<&OwnProducts>) -> PostRequest {
    let shown = own.and_then(|own| own.products.first());
    PostRequest {
        product_id: draft
            .product_id
            .clone()
            .or_else(|| shown.and_then(|product| product.id.clone())),
        ..draft.clone()
    }
}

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
    let store = use_draft_store(draft);
    let pages = navigator();
    let start = use_callback(move |event: FormEvent| {
        event.prevent_default();
        let request = build_shown_request(&draft.peek(), own.peek().as_ref());
        let problem = find_start_problem(&request, own.peek().as_ref());
        attempt.start(async move {
            if let Some(problem) = problem {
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
pub fn ShowIdeaField(draft: Signal<PostRequest>) -> Element {
    let idea = draft.read().idea.clone().unwrap_or_default();
    rsx! {
        div { class: "space-y-2",
            label { r#for: "idea", class: "block text-base font-semibold text-foreground", "What do you want to say?" }
            textarea { id: "idea", class: AREA, maxlength: 300, placeholder: "Our new decaf is here on Friday", value: "{idea}",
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
    let is_owner = use_session().can_choose_plan();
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
    let is_over = is_plan_over(use_session().find_plan_end(), allowance.as_ref());
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8",
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Create" }
            if is_over {
                ShowCreateEnd {}
            } else {
                ShowWriteStop { allowance: allowance.clone() }
                form { class: "flex flex-col gap-4", novalidate: true, onsubmit: start,
                    ShowIdeaField { draft }
                    match own() {
                        None => rsx! { div { class: "skeleton h-18 rounded-lg" } },
                        Some(own) => rsx! { ShowProductChoice { own, draft, is_plain: true } },
                    }
                    ShowWriteButton { attempt, allowance, on_read }
                }
                ShowSavedAdsLink {}
            }
            ShowPostRows {}
        }
    }
}

#[cfg(test)]
#[path = "start_tests.rs"]
mod tests;
