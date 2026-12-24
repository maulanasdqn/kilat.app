use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::credit_types::PlanView;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::plan::plan_words::count_left_percent;
use crate::views::plan::plan_words::format_credits_left;
use crate::views::plan::plan_words::format_plan_end;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::plan_words::format_work_line;

#[component]
pub fn ShowCredits() -> Element {
    let answer = use_api(|| async { fetch_json::<PlanView>("/credits").await });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
            ShowBackLink { to: Route::Settings {}, label: "Back" }
            h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Plan and credits" }
            match found {
                None => rsx! {
                    div { class: "skeleton h-14 rounded-lg" }
                    div { class: "skeleton h-40 rounded-lg" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(plan)) => rsx! { ShowPlan { plan } },
            }
        }
    }
}

#[component]
fn ShowPlan(plan: PlanView) -> Element {
    let percent = count_left_percent(&plan);
    let name = format_plan_name(plan.plan);
    let end = format_plan_end(&plan);
    let title = format_credits_left(plan.credits_left, plan.posts_left);
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold text-foreground", "{name}" }
            p { class: "text-base leading-6 text-foreground/80", "{end}" }
        }
        div { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            h2 { class: "text-xl font-bold text-foreground", "{title}" }
            div { class: "h-2 w-full overflow-hidden rounded-full bg-foreground/15", aria_hidden: true,
                div { class: "h-full rounded-full bg-foreground", style: "width: {percent}%" }
            }
            if plan.work.is_empty() {
                p { class: "text-base leading-6 text-foreground/80", "You used no credits yet. To look at ads and save them costs none" }
            }
            ul { class: "flex flex-col gap-2",
                for [work, credits] in plan.work.iter().map(format_work_line) {
                    li { key: "{work}", class: "flex items-center justify-between text-base leading-6",
                        span { class: "text-foreground", "{work}" }
                        span { class: "text-foreground/80", "{credits}" }
                    }
                }
            }
        }
    }
}
