use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_TYPE};
use reqwest::Method;
use serde_json::{json, Value};
use url::Url;

use super::open_web::{OpenWeb, WebAnswer, WebCall};
use super::parse::{build_home, find_next_url, find_problem, has_write_rights, read_saved};
use crate::domain::blog::{BlogAccess, BlogAnswer, BlogHome, BlogLogin, BlogProblem, BlogSite};
use crate::domain::blog_article::Article;
use crate::domain::media::MediaObject;

const API_STARTS: [&str; 2] = ["/wp-json", "/?rest_route="];
const MAX_JUMPS: usize = 4;
const JSON_TYPE: HeaderValue = HeaderValue::from_static("application/json");

pub struct WordpressSite {
    web: OpenWeb,
}

fn build_login_header(login: &BlogLogin) -> Result<HeaderValue, BlogProblem> {
    let text = STANDARD.encode(format!("{}:{}", login.user, login.password));
    let value = HeaderValue::from_str(&format!("Basic {text}"));
    let mut value = value.map_err(|_| BlogProblem::Login)?;
    value.set_sensitive(true);
    Ok(value)
}

fn build_call(access: BlogAccess<'_>, method: Method, route: &str) -> BlogAnswer<WebCall> {
    let api = &access.home.api;
    let route = if api.contains('?') {
        route.replace('?', "&")
    } else {
        route.to_string()
    };
    let url = Url::parse(&format!("{api}{route}")).map_err(|_| BlogProblem::Refused)?;
    let mut call = WebCall::new(method, url);
    call.headers
        .insert(AUTHORIZATION, build_login_header(access.login)?);
    Ok(call)
}

fn find_file_end(content_type: &str) -> &'static str {
    match content_type {
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "jpg",
    }
}

fn build_picture_headers(picture: &MediaObject) -> BlogAnswer<HeaderMap> {
    let end = find_file_end(&picture.content_type);
    let file = format!("attachment; filename=\"kilat.{end}\"");
    let build = |text: &str| HeaderValue::from_str(text).map_err(|_| BlogProblem::Picture);
    Ok(HeaderMap::from_iter([
        (CONTENT_TYPE, build(&picture.content_type)?),
        (CONTENT_DISPOSITION, build(&file)?),
    ]))
}

impl WordpressSite {
    pub fn new(web: OpenWeb) -> Self {
        Self { web }
    }

    async fn find_cause(&self, access: BlogAccess<'_>, problem: BlogProblem) -> BlogProblem {
        if problem != BlogProblem::Login {
            return problem;
        }
        match self.validate_login(access).await {
            Ok(()) => BlogProblem::Blocked,
            Err(problem) => problem,
        }
    }

    async fn send_draft(&self, access: BlogAccess<'_>, article: &Article) -> BlogAnswer<i64> {
        let picture = match &article.picture {
            Some(picture) => self.save_picture(access, picture).await?,
            None => 0,
        };
        let body = json!({
            "title": article.title, "content": article.html,
            "status": "draft", "featured_media": picture,
        });
        let answer = self.send_json(access, ("/wp/v2/posts", &body)).await?;
        Ok(read_saved(&answer)?.id)
    }

    async fn open_draft(
        &self,
        access: BlogAccess<'_>,
        (id, article): (i64, &Article),
    ) -> BlogAnswer<String> {
        let body = json!({
            "title": article.title, "content": article.html, "status": "publish",
        });
        let route = format!("/wp/v2/posts/{id}");
        let answer = self.send_json(access, (&route, &body)).await?;
        let saved = read_saved(&answer)?;
        if !saved.is_out {
            return Err(BlogProblem::Rights);
        }
        Ok(saved.link)
    }

    async fn read_index(&self, mut url: Url) -> BlogAnswer<(Url, WebAnswer)> {
        for _ in 0..MAX_JUMPS {
            let call = WebCall::new(Method::GET, url.clone());
            let answer = self.web.send(call).await?;
            match find_next_url(&answer, &url) {
                Some(next) => url = next,
                None => return Ok((url, answer)),
            }
        }
        Err(BlogProblem::Refused)
    }

    async fn send_json(
        &self,
        access: BlogAccess<'_>,
        (route, body): (&str, &Value),
    ) -> BlogAnswer<WebAnswer> {
        let mut call = build_call(access, Method::POST, route)?;
        call.headers.insert(CONTENT_TYPE, JSON_TYPE);
        call.body = body.to_string().into_bytes();
        self.web.send(call).await
    }

    async fn save_picture(&self, access: BlogAccess<'_>, picture: &MediaObject) -> BlogAnswer<i64> {
        let mut call = build_call(access, Method::POST, "/wp/v2/media")?;
        call.headers.extend(build_picture_headers(picture)?);
        call.body.clone_from(&picture.bytes);
        let answer = self.web.send(call).await?;
        let is_open = |problem| matches!(problem, BlogProblem::Login | BlogProblem::Silent);
        let saved = read_saved(&answer);
        let saved = saved.map_err(|problem| {
            if is_open(problem) {
                problem
            } else {
                BlogProblem::Picture
            }
        });
        Ok(saved?.id)
    }
}

fn find_site_root(url: &Url, start: &str) -> Url {
    let path = url.path().trim_end_matches('/');
    let path = path.strip_suffix(start).unwrap_or(path);
    let mut root = url.clone();
    root.set_path(path);
    root.set_query(None);
    root.set_fragment(None);
    root
}

#[async_trait]
impl BlogSite for WordpressSite {
    async fn find_home(&self, address: &str) -> BlogAnswer<BlogHome> {
        let scheme = if self.web.has_local { "http" } else { "https" };
        for start in API_STARTS {
            let url = format!("{scheme}://{address}{start}/");
            let url = Url::parse(&url).map_err(|_| BlogProblem::Refused)?;
            let Ok((url, answer)) = self.read_index(url).await else {
                continue;
            };
            let root = find_site_root(&url, start);
            let api = format!("{}{start}", root.as_str().trim_end_matches('/'));
            if let Some(home) = build_home(&answer, (&root, &api)) {
                return Ok(home);
            }
        }
        Err(BlogProblem::Refused)
    }

    async fn validate_login(&self, access: BlogAccess<'_>) -> BlogAnswer<()> {
        let call = build_call(access, Method::GET, "/wp/v2/users/me?context=edit")?;
        let answer = self.web.send(call).await?;
        if let Some(problem) = find_problem(&answer) {
            return Err(problem);
        }
        if has_write_rights(&answer) {
            return Ok(());
        }
        Err(BlogProblem::Rights)
    }

    async fn save_draft(&self, access: BlogAccess<'_>, article: &Article) -> BlogAnswer<i64> {
        match self.send_draft(access, article).await {
            Err(problem) => Err(self.find_cause(access, problem).await),
            saved => saved,
        }
    }

    async fn publish_draft(
        &self,
        access: BlogAccess<'_>,
        draft: (i64, &Article),
    ) -> BlogAnswer<String> {
        match self.open_draft(access, draft).await {
            Err(problem) => Err(self.find_cause(access, problem).await),
            link => link,
        }
    }
}
