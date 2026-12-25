use reqwest::header::LOCATION;
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use super::open_web::WebAnswer;
use crate::domain::blog::{BlogHome, BlogProblem};

const POST_SPACE: &str = "wp/v2";
const APPROVE_KEY: &str = "/authentication/application-passwords/endpoints/authorization";
const WRITE_RIGHTS: [&str; 2] = ["publish_posts", "upload_files"];

#[derive(Deserialize)]
struct SiteIndex {
    #[serde(default)]
    namespaces: Vec<String>,
}

#[derive(Deserialize)]
struct SavedRow {
    id: i64,
    #[serde(default)]
    link: String,
    #[serde(default)]
    status: String,
}

pub struct SavedPost {
    pub id: i64,
    pub link: String,
    pub is_out: bool,
}

pub fn find_problem(answer: &WebAnswer) -> Option<BlogProblem> {
    match answer.status.as_u16() {
        200..=299 => None,
        401 | 403 => Some(BlogProblem::Login),
        404 | 410 => Some(BlogProblem::Gone),
        408 | 425 | 429 | 500..=599 => Some(BlogProblem::Silent),
        _ => Some(BlogProblem::Refused),
    }
}

pub fn read_json(answer: &WebAnswer) -> Option<Value> {
    let start = answer.body.iter().position(|byte| b"{[".contains(byte))?;
    serde_json::from_slice(&answer.body[start..]).ok()
}

pub fn find_next_url(answer: &WebAnswer, url: &Url) -> Option<Url> {
    let next = answer.headers.get(LOCATION)?.to_str().ok()?;
    let is_moved = answer.status.is_redirection();
    is_moved.then(|| url.join(next).ok()).flatten()
}

fn find_approve_page(index: &Value, address: &Url) -> Option<String> {
    let page = Url::parse(index.pointer(APPROVE_KEY)?.as_str()?).ok()?;
    let is_same = page.host_str() == address.host_str() && page.scheme() == address.scheme();
    is_same.then(|| page.to_string())
}

pub fn build_home(answer: &WebAnswer, (address, api): (&Url, &str)) -> Option<BlogHome> {
    let index = read_json(answer).filter(|_| answer.status.is_success())?;
    let site: SiteIndex = serde_json::from_value(index.clone()).ok()?;
    let has_posts = site.namespaces.iter().any(|space| space == POST_SPACE);
    has_posts.then(|| BlogHome {
        address: address.as_str().trim_end_matches('/').to_string(),
        api: api.to_string(),
        approve_page: find_approve_page(&index, address),
    })
}

pub fn has_write_rights(answer: &WebAnswer) -> bool {
    let Some(person) = read_json(answer) else {
        return false;
    };
    let has_right = |right: &&str| person["capabilities"][*right] == Value::Bool(true);
    WRITE_RIGHTS.iter().all(has_right)
}

pub fn read_saved(answer: &WebAnswer) -> Result<SavedPost, BlogProblem> {
    if let Some(problem) = find_problem(answer) {
        return Err(problem);
    }
    let row = read_json(answer).and_then(|row| serde_json::from_value::<SavedRow>(row).ok());
    let row = row.ok_or(BlogProblem::Refused)?;
    Ok(SavedPost {
        id: row.id,
        is_out: row.status == "publish",
        link: row.link,
    })
}
