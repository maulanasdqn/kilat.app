use std::str::FromStr;
use std::sync::LazyLock;
use std::time::Duration;

use chrono_tz::Tz;
use dioxus::prelude::*;
use dioxus::server::axum::extract::Request;
use dioxus::server::axum::http::header::CACHE_CONTROL;
use dioxus::server::axum::http::header::COOKIE;
use dioxus::server::axum::http::header::SET_COOKIE;
use dioxus::server::axum::http::HeaderValue;
use dioxus::server::axum::http::Method;
use dioxus::server::axum::middleware::from_fn;
use dioxus::server::axum::middleware::Next;
use dioxus::server::axum::response::Response;
use futures_util::future::join_all;
use reqwest::Client;
use tower_http::compression::CompressionLayer;

use crate::api::brand_types::Brand;
use crate::api::early::EarlyAnswers;
use crate::api::page_cookies::find_cookie;
use crate::api::session::ACCOUNT_PATH;
use crate::clock::CLOCK_COOKIE;
use crate::local_time::ZONE_COOKIE;
use crate::old_address::add_old_addresses;
use crate::page_files::add_page_files;
use crate::route::Route;
use crate::views::early_paths::is_link_token;
use crate::views::early_paths::list_early_paths;
use crate::views::market::BRAND_PATH;
use crate::views::market::COUNTRIES_PATH;
use crate::views::shared_board::build_board_path;

const LONGEST_WAIT: Duration = Duration::from_millis(1_500);
const FIRST_ZONE: &str = "UTC";
const SESSION_COOKIE: &str = "kilat_session";
const PRIVATE_PAGE: HeaderValue = HeaderValue::from_static("private, no-cache");

static CARRIER: LazyLock<Client> = LazyLock::new(Client::new);
static API_URL: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("API_URL").ok());

struct Reader {
    api_url: &'static str,
    cookie: Option<HeaderValue>,
    zone: String,
}

struct ApiReply {
    row: (String, String),
    new_cookie: Option<HeaderValue>,
}

impl Reader {
    async fn read(&self, path: &str) -> Option<ApiReply> {
        let url = format!("{}/api/v1{path}", self.api_url);
        let mut request = CARRIER.get(url).timeout(LONGEST_WAIT);
        if let Some(cookie) = self.cookie.clone() {
            request = request.header(COOKIE, cookie);
        }
        let response = request.send().await.ok()?;
        let response = response.error_for_status().ok()?;
        let new_cookie = response.headers().get(SET_COOKIE).cloned();
        let body = response.text().await.ok()?;
        Some(ApiReply {
            row: (path.to_string(), body),
            new_cookie,
        })
    }

    async fn read_all(&self, paths: &[String]) -> Vec<ApiReply> {
        let replies = join_all(paths.iter().map(|path| self.read(path))).await;
        replies.into_iter().flatten().collect()
    }

    async fn read_page(&self, route: &Route) -> Option<(EarlyAnswers, Option<HeaderValue>)> {
        if let Route::SharedBoard { token } = route {
            is_link_token(token).then_some(())?;
            let reply = self.read(&build_board_path(token)).await?;
            let rows = vec![reply.row];
            return Some((EarlyAnswers { rows }, None));
        }
        self.cookie.as_ref()?;
        let first = [ACCOUNT_PATH, BRAND_PATH, COUNTRIES_PATH].map(String::from);
        let mut replies = self.read_all(&first).await;
        let new_cookie = replies.iter().find_map(|reply| reply.new_cookie.clone());
        let mut answers = EarlyAnswers::default();
        answers
            .rows
            .extend(replies.drain(..).map(|reply| reply.row));
        answers.find_body(ACCOUNT_PATH)?;
        if let Some(brand) = answers.find::<Brand>(BRAND_PATH) {
            let replies = self
                .read_all(&list_early_paths(route, (&brand, &self.zone)))
                .await;
            answers
                .rows
                .extend(replies.into_iter().map(|reply| reply.row));
        }
        Some((answers, new_cookie))
    }
}

fn find_zone(cookie: &HeaderValue) -> String {
    let text = cookie.to_str().unwrap_or_default();
    let zone = find_cookie(text, ZONE_COOKIE).filter(|zone| zone.parse::<Tz>().is_ok());
    zone.unwrap_or(FIRST_ZONE).replace('+', "%2B")
}

fn find_reader(request: &Request) -> Option<Reader> {
    let api_url = API_URL.as_deref()?;
    let mut lines = request.headers().get_all(COOKIE).iter();
    let has_session = |line: &&HeaderValue| {
        let text = line.to_str().unwrap_or_default();
        let mut names = [SESSION_COOKIE, CLOCK_COOKIE, ZONE_COOKIE].iter();
        names.all(|name| find_cookie(text, name).is_some())
    };
    let cookie = lines.find(has_session).cloned();
    let zone = cookie.as_ref().map(find_zone).unwrap_or_default();
    let reader = Reader {
        api_url,
        cookie,
        zone,
    };
    (request.method() == Method::GET).then_some(reader)
}

fn find_page(request: &Request) -> Option<Route> {
    let address = request.uri().path_and_query()?.as_str();
    let is_file = request.uri().path().contains('.') || address.starts_with("/_");
    let route = Route::from_str(address).ok().filter(|_| !is_file)?;
    (!matches!(route, Route::NotFound { .. })).then_some(route)
}

async fn add_early_answers(mut request: Request, next: Next) -> Response {
    let (Some(reader), Some(route)) = (find_reader(&request), find_page(&request)) else {
        return next.run(request).await;
    };
    let Some((answers, new_cookie)) = reader.read_page(&route).await else {
        return next.run(request).await;
    };
    request.extensions_mut().insert(answers);
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, PRIVATE_PAGE);
    if let Some(cookie) = new_cookie {
        headers.append(SET_COOKIE, cookie);
    }
    response
}

pub fn start_server(app: fn() -> Element) {
    dioxus::serve(move || async move {
        let router = add_old_addresses(add_page_files(dioxus::server::router(app)));
        let router = router.layer(from_fn(add_early_answers));
        Ok(router.layer(CompressionLayer::new()))
    });
}
