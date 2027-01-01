use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::early::use_is_loading;
use crate::api::post_list_types::PostCounts;
use crate::api::post_list_types::PostGroup;
use crate::api::post_list_types::PostList;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::list_words::build_group_path;
use crate::views::create::list_words::build_months;
use crate::views::create::list_words::format_empty_group;
use crate::views::create::list_words::list_other_groups;
use crate::views::create::post_poll::use_list_poll;
use crate::views::create::post_rows::ShowGroupRow;
use crate::views::create::top_posts::ShowTopPosts;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::ListControls;

const SEARCH: &str = "Search your words and products";
const SEARCH_DELAY_MILLIS: u32 = 300;
const NOTE: &str =
    "A post that you use again costs no credits. We check the price in your shop first";
const MORE: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";
const START: ListStart = ListStart {
    view: "",
    extra: "",
    build_route: |list| Route::PostList { list },
};

#[component]
pub fn ShowPostList(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, START);
    let path = use_callback(move |()| {
        let (view, search) = ((controls.source)(), (controls.search)());
        build_group_path((&view, &search), (controls.page)())
    });
    let found = use_api(move || {
        let (search, path) = ((controls.search)(), path.call(()));
        async move {
            if !search.trim().is_empty() {
                wait_for_millis(SEARCH_DELAY_MILLIS).await;
            }
            fetch_json::<PostList>(&path).await
        }
    });
    let is_loading = use_is_loading(found);
    use_list_poll(found, path);
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            h1 { class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "Your posts" }
            ShowPostSearch { controls, is_loading }
            match &*found.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(list)) => rsx! {
                    ShowGroupTabs { counts: list.counts, group: list.group, controls }
                    ShowMonths { list: list.clone(), controls, is_loading }
                },
            }
        }
    }
}

#[component]
fn ShowPostSearch(controls: ListControls, is_loading: bool) -> Element {
    let (mut search, mut page) = (controls.search, controls.page);
    let (icon, look) = if is_loading {
        (IconName::Loader, "animate-spin text-muted-foreground")
    } else {
        (IconName::Search, "text-muted-foreground")
    };
    rsx! {
        label { class: "flex h-14 items-center gap-3 rounded-lg border border-foreground/40 bg-card px-4 focus-within:border-primary",
            ShowIcon { name: icon, class: look }
            input { class: "w-full min-w-0 bg-transparent text-base text-foreground outline-none placeholder:text-muted-foreground", r#type: "search", aria_label: SEARCH, placeholder: SEARCH, value: "{search}",
                oninput: move |event| { search.set(event.value()); page.set(1); }
            }
        }
    }
}

#[component]
fn ShowGroupTabs(counts: PostCounts, group: PostGroup, controls: ListControls) -> Element {
    let get_look = |is_open| {
        if is_open {
            "border-primary bg-primary text-primary-foreground"
        } else {
            "border-foreground/40 text-foreground hover:bg-muted"
        }
    };
    rsx! {
        div { class: "flex gap-2", role: "group", aria_label: "Groups",
            for tab in PostGroup::TABS {
                button { key: "{tab.get_key()}", r#type: "button", class: "min-h-11 grow cursor-pointer rounded-lg border px-2 text-[0.9375rem] font-semibold {get_look(tab == group)}",
                    aria_pressed: tab == group,
                    onclick: move |_| controls.set_view(tab.get_key().to_string()),
                    "{tab.get_name()} {counts.count_group(tab)}"
                }
            }
        }
    }
}

#[component]
fn ShowMonths(list: PostList, controls: ListControls, is_loading: bool) -> Element {
    let group = list.group;
    let mut page = controls.page;
    if list.posts.is_empty() {
        return rsx! { ShowEmptyGroup { counts: list.counts, group, controls } };
    }
    let mut load_more = move || {
        if !is_loading {
            page += 1;
        }
    };
    rsx! {
        ShowTopPosts { rows: list.top }
        for (month , rows) in build_months(list.posts, group) {
            section { key: "{month}", class: "flex flex-col gap-5",
                if !month.is_empty() {
                    h2 { class: "text-xl font-bold leading-7 text-foreground", "{month}" }
                }
                for row in rows {
                    ShowGroupRow { key: "{row.post.id}", row, group }
                }
            }
        }
        if list.has_more && is_loading {
            button { r#type: "button", class: MORE, disabled: true, "More posts load…" }
        } else if list.has_more {
            button { r#type: "button", class: MORE, onclick: move |_| load_more(),
                onvisible: move |event| if event.is_intersecting().unwrap_or(false) { load_more() },
                "Show more posts"
            }
        }
        if group == PostGroup::WentOut {
            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{NOTE}" }
        }
    }
}

#[component]
fn ShowEmptyGroup(counts: PostCounts, group: PostGroup, controls: ListControls) -> Element {
    let has_search = !(controls.search)().trim().is_empty();
    rsx! {
        p { role: "status", class: "text-base leading-6 text-muted-foreground", "{format_empty_group(group, has_search)}" }
        if has_search {
            for (other , label) in list_other_groups(counts, group) {
                button { key: "{label}", r#type: "button", class: MORE, onclick: move |_| controls.set_view(other.get_key().to_string()), "{label}" }
            }
        }
    }
}
