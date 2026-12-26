use dioxus::server::axum::extract::Request;
use dioxus::server::axum::response::Redirect;
use dioxus::server::axum::routing::get;
use dioxus::server::axum::Router;

use crate::route::Route;
use crate::views::list_query::ListQuery;

const START: &str = "/zonehook";
const BILLS: &str = "tab=billing";
const ID_LENGTH: usize = 36;

fn is_post_id(id: &str) -> bool {
    let is_known = |letter: char| letter.is_ascii_hexdigit() || letter == '-';
    id.len() == ID_LENGTH && id.chars().all(is_known)
}

fn find_post(id: Option<&str>) -> Route {
    id.map_or(Route::Create {}, |id| Route::PostPage {
        id: id.to_string(),
    })
}

fn find_settings(query: &str) -> Route {
    if query.split('&').any(|word| word == BILLS) {
        return Route::Credits {};
    }
    Route::Settings {}
}

fn find_app_page((page, id): (&str, Option<&str>), query: &str) -> Route {
    let id = id.filter(|id| is_post_id(id));
    match page {
        "create" | "studio" | "first-post" => find_post(id),
        "post" if id.is_some() => Route::PhonePost {
            id: id.unwrap_or_default().to_string(),
        },
        "post" | "publish" | "calendar" => Route::Publish {},
        "approvals" | "inbox" => Route::Waiting {},
        "results" | "analytics" => Route::Results {
            list: ListQuery::default(),
        },
        "discover" | "research" | "opportunities" => Route::Ads {
            list: ListQuery::default(),
        },
        "settings" => find_settings(query),
        "account" => Route::OwnAccount {},
        "brand" | "more" => Route::Settings {},
        "login" | "magic-link" | "two-factor" => Route::LogIn {},
        "register" => Route::SignUp {
            shop: String::new(),
        },
        "forgot-password" | "reset-password" => Route::ResetPassword {},
        _ => Route::Dashboard {},
    }
}

pub fn find_new_page(path: &str, query: &str) -> Route {
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    match parts.next() {
        Some("app") => {
            let page = parts.next().unwrap_or_default();
            find_app_page((page, parts.next()), query)
        }
        Some("privacy" | "data-deletion") => Route::Privacy {},
        Some("terms") => Route::Terms {},
        _ => Route::Dashboard {},
    }
}

async fn send_to_page(request: Request) -> Redirect {
    let address = request.uri();
    let path = address.path().strip_prefix(START).unwrap_or_default();
    let page = find_new_page(path, address.query().unwrap_or_default());
    Redirect::permanent(&page.to_string())
}

pub fn add_old_addresses(router: Router) -> Router {
    router
        .route(START, get(send_to_page))
        .route("/zonehook/", get(send_to_page))
        .route("/zonehook/{*path}", get(send_to_page))
}

#[cfg(test)]
#[path = "old_address_tests.rs"]
mod tests;
