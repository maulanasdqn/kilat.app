use std::net::SocketAddr;
use std::time::Duration;

use reqwest::header::HeaderMap;
use reqwest::redirect::Policy;
use reqwest::{Client, Method, StatusCode};
use url::Url;

use crate::domain::blog::BlogProblem;
use crate::domain::public_address::is_public_address;

const TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_ANSWER: usize = 4 * 1024 * 1024;
const WEB_PORT: u16 = 443;
const AGENT: &str = "kilat";

#[derive(Debug, Clone, Copy, Default)]
pub struct OpenWeb {
    pub has_local: bool,
}

pub struct WebCall {
    pub method: Method,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

pub struct WebAnswer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl WebCall {
    pub fn new(method: Method, url: Url) -> Self {
        Self {
            method,
            url,
            headers: HeaderMap::new(),
            body: Vec::new(),
        }
    }
}

impl OpenWeb {
    fn is_open_url(self, url: &Url) -> bool {
        let is_plain = url.username().is_empty() && url.password().is_none();
        let is_web = url.scheme() == "https" && url.port().unwrap_or(WEB_PORT) == WEB_PORT;
        is_plain && (is_web || self.has_local)
    }

    async fn find_addresses(self, url: &Url) -> Option<(String, Vec<SocketAddr>)> {
        let host = url.host_str()?.trim_matches(['[', ']']).to_string();
        let port = url.port_or_known_default()?;
        let found = tokio::net::lookup_host((host.as_str(), port)).await.ok()?;
        let found: Vec<SocketAddr> = found.collect();
        let is_open = |address: &SocketAddr| self.has_local || is_public_address(address.ip());
        let can_use = !found.is_empty() && found.iter().all(is_open);
        can_use.then_some((host, found))
    }

    pub async fn send(self, call: WebCall) -> Result<WebAnswer, BlogProblem> {
        if !self.is_open_url(&call.url) {
            return Err(BlogProblem::Refused);
        }
        let found = self.find_addresses(&call.url).await;
        let (host, addresses) = found.ok_or(BlogProblem::Silent)?;
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .resolve_to_addrs(&host, &addresses)
            .user_agent(AGENT)
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(TIMEOUT)
            .build()
            .map_err(|_| BlogProblem::Silent)?;
        let request = client.request(call.method, call.url).headers(call.headers);
        let answer = request.body(call.body).send().await;
        read_answer(answer.map_err(|_| BlogProblem::Silent)?).await
    }
}

async fn read_answer(mut answer: reqwest::Response) -> Result<WebAnswer, BlogProblem> {
    let (status, headers) = (answer.status(), answer.headers().clone());
    let mut body = Vec::new();
    while let Some(part) = answer.chunk().await.map_err(|_| BlogProblem::Silent)? {
        if body.len() + part.len() > MAX_ANSWER {
            return Err(BlogProblem::Refused);
        }
        body.extend_from_slice(&part);
    }
    Ok(WebAnswer {
        status,
        headers,
        body,
    })
}

#[cfg(test)]
#[path = "open_web_tests.rs"]
mod tests;
