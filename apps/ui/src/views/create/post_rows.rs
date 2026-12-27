use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_list_types::PostGroup;
use crate::api::post_list_types::PostList;
use crate::api::post_list_types::PostRow;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::list_words::format_row_line;
use crate::views::create::post_again::ShowPostAgain;
use crate::views::create::post_again::ROW_ACTION;
use crate::views::create::post_poll::use_list_poll;
use crate::views::create::post_words::format_post_title;
use crate::views::create::product::ShowPostPicture;
use crate::views::create::team_key::use_team_key;
use crate::views::create::waiting_post::find_wait_line;
use crate::views::create::waiting_post::format_state_line;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

const NEWEST: i64 = 3;

#[component]
pub fn ShowPostRows() -> Element {
    let path = use_callback(|()| format!("/posts/groups?group=all&max={NEWEST}"));
    let team = use_team_key();
    let found = use_api(move || {
        team();
        let path = path.call(());
        async move { fetch_json::<PostList>(&path).await }
    });
    use_list_poll(found, path);
    let list = ListQuery::default();
    rsx! {
        match &*found.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(found)) if found.posts.is_empty() => rsx! {},
            Some(Ok(found)) => rsx! {
                section { class: "flex flex-col gap-3",
                    h2 { class: "text-xl font-bold text-foreground", "Your posts" }
                    for row in found.posts.clone() {
                        ShowPostRow { key: "{row.post.id}", post: row.post }
                    }
                    if found.counts.count_all() > NEWEST {
                        Link { to: Route::PostList { list }, class: TEXT_LINK, "All {found.counts.count_all()} posts" }
                    }
                }
            },
        }
    }
}

fn get_state_look(post: &Post) -> &'static str {
    if post.has_open_claim() {
        "font-semibold text-warning"
    } else {
        "text-muted-foreground"
    }
}

#[component]
fn ShowPostRow(post: Post) -> Element {
    let line = format_state_line(&post, use_session().is_brand_waiting());
    let look = get_state_look(&post);
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    rsx! {
        Link { to, class: "flex items-center gap-4 rounded-lg bg-muted p-3 hover:bg-muted/70",
            ShowPostPicture { image: post.product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-6 {look}", "{line}" }
            }
        }
    }
}

#[component]
pub fn ShowGroupRow(row: PostRow, group: PostGroup) -> Element {
    let is_waiting = use_session().is_brand_waiting();
    let line =
        find_wait_line(&row.post, is_waiting).unwrap_or_else(|| format_row_line(&row, group));
    let post = row.post;
    let id = post.id.clone();
    let can_plan =
        group == PostGroup::Ready && post.state == PostState::Ready && !post.has_open_claim();
    let can_plan = can_plan && post.can_plan() && !is_waiting;
    let page = Route::PostPage { id: id.clone() };
    rsx! {
        div { class: "flex items-start gap-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-18" }
            div { class: "flex min-w-0 flex-1 flex-col items-start gap-0.5",
                Link { to: page, class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground hover:underline", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] {get_state_look(&post)}", "{line}" }
                if can_plan {
                    Link { to: Route::Places { id }, class: ROW_ACTION, aria_label: "Plan this post: {format_post_title(&post)}", "Plan this post" }
                } else if group == PostGroup::WentOut && post.can_plan() && !is_waiting {
                    ShowPostAgain { post: post.clone() }
                }
            }
        }
    }
}
