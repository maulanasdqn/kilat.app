use dioxus::prelude::*;

use crate::api::article_types::ArticleWords;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::create::article::article_end::ShowArticleEnd;
use crate::views::create::article::article_rows::ShowArticleRows;
use crate::views::create::article::article_words::find_place;
use crate::views::create::article::article_words::format_read_time;
use crate::views::create::article::article_words::ArticlePlace;
use crate::views::create::article::claim_card::ShowClaimCard;
use crate::views::create::article::paper::ShowPaper;
use crate::views::create::article::part_sheet::ShowPartSheet;
use crate::views::create::use_left_words;
use crate::views::create::use_price_turn;
use crate::views::create::ShowDeletePost;
use crate::views::create::ShowLeftPart;
use crate::views::create::ShowSourceAd;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::format_plan_line;
use crate::views::yes::ShowOwnerNote;

type OpenPart = (ArticlePlace, String);

fn find_part(words: &ArticleWords, wanted: String) -> OpenPart {
    (find_place(words, &wanted), wanted)
}

fn use_claim_edit(post: &Post, mut is_open: Signal<bool>) -> Signal<Option<OpenPart>> {
    let mut place = use_signal(|| None);
    let words = post.build_article_words();
    let sentence = post.claims.first().map(|claim| claim.sentence.clone());
    use_effect(use_reactive!(|(words, sentence)| {
        if is_open() {
            is_open.set(false);
            place.set(Some(find_part(&words, sentence.unwrap_or_default())));
        }
    }));
    place
}

#[component]
pub fn ShowArticlePage(
    post: Post,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let mut place = use_claim_edit(&post, is_open);
    let price = use_price_turn(&post, on_change);
    let left = use_left_words(&post);
    let is_waiting = use_session().is_brand_waiting();
    let can_change = !is_waiting && post.state == PostState::Ready;
    let words = post.build_article_words();
    let left_words = words.clone();
    let on_open = can_change
        .then(|| EventHandler::new(move |wanted| place.set(Some((wanted, String::new())))));
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "Saved" }
        }
        ShowBrandLine {}
        ShowArticleHead { post: post.clone(), can_change }
        ShowOwnerNote { post: post.clone(), on_change }
        if can_change {
            ShowLeftPart { id: post.id.clone(), left, on_open: move |word: String| place.set(Some(find_part(&left_words, word))), on_change }
            ShowClaimCard { post: post.clone(), on_change, on_edit: move |sentence: String| place.set(Some(find_part(&words, sentence))) }
        }
        ShowPaper { post: post.clone(), on_open }
        ShowArticleRows { post: post.clone() }
        ShowDeletePost { id: post.id.clone(), noun: "article" }
        ShowArticleEnd { post: post.clone(), price, on_check }
        if let Some((open, wanted)) = place() {
            ShowPartSheet { post, place: open, wanted, on_change, on_close: move |()| place.set(None) }
        }
    }
}

#[component]
fn ShowArticleHead(post: Post, can_change: bool) -> Element {
    let minutes = post.article.view.as_ref().map_or(1, |view| view.minutes);
    let time = format_read_time(minutes);
    let plan = format_plan_line(&post);
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { tabindex: "-1", class: "text-2xl font-bold leading-8 tracking-tight text-foreground outline-none", "Your article" }
            if let Some(plan) = plan {
                p { class: "text-base leading-6 text-foreground", "{plan}" }
            }
            p { class: "text-base leading-6 text-muted-foreground",
                "{time}"
                if can_change {
                    ". "
                    span { class: "lg:hidden", "Tap a part to change it" }
                    span { class: "hidden lg:inline", "Click a part to change it" }
                }
            }
            ShowSourceAd { ad_id: post.ad_id.clone() }
            if let Some(problem) = post.problem {
                p { role: "alert", class: "mt-2 rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
            }
        }
    }
}
