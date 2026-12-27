use dioxus::prelude::*;

use crate::api::own_brand_calls::open_own_brand;
use crate::browser::open_address;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowSplashScreen;

const HOME: &str = "/";
const MISSING: &str = "This brand is not in your account";
const MISSING_DETAIL: &str = "Somebody removed it, or you are in a different account";

pub fn find_wanted_page(path: &str) -> String {
    let is_local = path.starts_with('/') && !path.starts_with("//") && !path.contains('\\');
    let route = path.parse::<Route>().ok().filter(|_| is_local);
    let route = route.filter(|route| {
        matches!(
            route,
            Route::AdPage { .. }
                | Route::MakeVersion { .. }
                | Route::ShopPrices { .. }
                | Route::Rival { .. }
                | Route::LateDays {}
                | Route::WeekWriting {}
                | Route::WeekIdeas {}
                | Route::Brands { .. }
                | Route::OwnWork {}
                | Route::PostPage { .. }
                | Route::Plans {}
                | Route::EmptyCredits { .. }
                | Route::LateBillPage {}
                | Route::Weekly {}
                | Route::Create {}
        )
    });
    route.map_or_else(|| HOME.to_string(), |route| route.to_string())
}

#[component]
pub fn ShowOpenBrand(id: String, to: String) -> Element {
    let attempt = use_attempt();
    use_hook(move || {
        attempt.start(async move {
            match open_own_brand(&id).await {
                Err(error) if error.is_missing() => {
                    return Err(Problem::build(MISSING, MISSING_DETAIL));
                }
                opened => opened?,
            }
            open_address(&find_wanted_page(&to));
            Ok(())
        });
    });
    if attempt.find_problem().is_none() {
        return rsx! { ShowSplashScreen {} };
    }
    rsx! {
        div { class: "mx-auto max-w-lg space-y-4 pt-8",
            ShowProblemBox { attempt }
            Link { to: Route::Dashboard {}, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground underline", "Go to Home" }
        }
    }
}

#[cfg(test)]
#[path = "open_brand_tests.rs"]
mod tests;
