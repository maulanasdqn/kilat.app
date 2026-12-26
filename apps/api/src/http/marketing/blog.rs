use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::application::blog_service::NewLogin;
use kilat_core::domain::blog::{parse_address, BlogHome, BlogLogin, BlogStart};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_place::PostPlace;
use kilat_core::infrastructure::secret_token::{build_secret_token, build_token_hash};
use url::Url;
use uuid::Uuid;

use super::blog_state::{AddressRequest, BlogPage, BlogView, FinishRequest, PasswordRequest};
use super::blog_words::{build_home_error, build_login_error};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const OLD_START: &str = "This login took too long. Start again.";
const APP_NAME: &str = "kilat";

async fn build_blog_view(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<BlogView, DomainError> {
    let blog = &state.marketing.blog;
    let is_open = blog.service.is_some();
    let Some(link) = blog.find_link(member.workspace_id).await? else {
        let brand = state
            .marketing
            .brands
            .find_brand(member.workspace_id)
            .await?;
        return Ok(BlogView {
            is_open,
            brand_site: brand.details.website,
            ..BlogView::default()
        });
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    let rows = posts.list_planned(member.workspace_id).await?;
    let plans = rows.iter().filter_map(|post| post.plan.as_ref());
    let planned = plans.filter(|plan| plan.auto_places.contains(&PostPlace::Wordpress));
    Ok(BlogView {
        is_open,
        name: Some(link.home.format_name().to_string()),
        address: Some(link.home.address),
        is_lost: link.is_lost,
        planned_count: planned.count(),
        ..BlogView::default()
    })
}

fn build_approve_page(
    state: &AppState,
    home: &BlogHome,
    (key, post_id): (&str, Option<Uuid>),
) -> Option<String> {
    let mut page = Url::parse(home.approve_page.as_deref()?).ok()?;
    let post = post_id.map(|id| format!("&post={id}")).unwrap_or_default();
    let service = &state.accounts.service;
    let back = service.build_page_link(&format!("/blog/connected?turn={key}{post}"));
    page.query_pairs_mut()
        .append_pair("app_name", APP_NAME)
        .append_pair("success_url", &back)
        .append_pair("reject_url", &back);
    Some(page.to_string())
}

async fn save_login(state: &AppState, new: NewLogin) -> Result<(), DomainError> {
    let name = new.home.format_name().to_string();
    let service = state.marketing.blog.find_service()?;
    let saved = service.save_login(new, Utc::now()).await?;
    saved.map_err(|problem| build_login_error(problem, &name))
}

#[utoipa::path(get, path = "/api/v1/blog", tag = "Blog", security(("api_key" = [])),
    responses((status = 200, body = BlogView, description = "The WordPress site of the workspace")))]
pub async fn read_blog(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<BlogView>> {
    Ok(Json(build_blog_view(&state, &member).await?))
}

#[utoipa::path(post, path = "/api/v1/blog/start", tag = "Blog", security(("api_key" = [])),
    request_body = AddressRequest,
    responses((status = 200, body = BlogPage, description = "The page of the site where the person accepts kilat"),
              (status = 400, description = "kilat found no WordPress at this address"),
              (status = 503, description = "WordPress is not open on this server")))]
pub async fn start_blog(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<AddressRequest>,
) -> ApiResult<Json<BlogPage>> {
    let service = state.marketing.blog.try_take(&member)?;
    let address = parse_address(&body.address)?;
    let found = service.parts.site.find_home(&address).await;
    let home = found.map_err(|problem| build_home_error(problem, &address))?;
    let key = build_secret_token();
    let start = BlogStart {
        key: build_token_hash(&key),
        workspace_id: member.workspace_id,
        person_id: member.person_id,
        home: home.clone(),
        started_at: Utc::now(),
    };
    service.parts.links.save_start(&start).await?;
    Ok(Json(BlogPage {
        approve_page: build_approve_page(&state, &home, (&key, body.post_id)),
        name: home.format_name().to_string(),
    }))
}

#[utoipa::path(post, path = "/api/v1/blog/finish", tag = "Blog", security(("api_key" = [])),
    request_body = FinishRequest,
    responses((status = 200, body = BlogView, description = "kilat can post to the site"),
              (status = 400, description = "The login is old, or the site refuses it")))]
pub async fn connect_blog(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<FinishRequest>,
) -> ApiResult<Json<BlogView>> {
    let service = state.marketing.blog.try_take(&member)?;
    let links = &service.parts.links;
    let start = links.take_start(&build_token_hash(&body.key)).await?;
    let owner = (member.workspace_id, member.person_id);
    let start = start.filter(|start| (start.workspace_id, start.person_id) == owner);
    let start = start.filter(|start| !start.is_over(Utc::now()));
    let start = start.ok_or_else(|| DomainError::InvalidInput(OLD_START.to_string()))?;
    let new = NewLogin {
        workspace_id: member.workspace_id,
        person_id: member.person_id,
        home: start.home,
        login: BlogLogin {
            user: body.user,
            password: body.password,
        },
    };
    save_login(&state, new).await?;
    Ok(Json(build_blog_view(&state, &member).await?))
}

#[utoipa::path(post, path = "/api/v1/blog/password", tag = "Blog", security(("api_key" = [])),
    request_body = PasswordRequest,
    responses((status = 200, body = BlogView, description = "kilat can post to the site"),
              (status = 400, description = "kilat found no WordPress, or the site refuses the password")))]
pub async fn save_blog_password(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<PasswordRequest>,
) -> ApiResult<Json<BlogView>> {
    let service = state.marketing.blog.try_take(&member)?;
    let address = parse_address(&body.address)?;
    let found = service.parts.site.find_home(&address).await;
    let new = NewLogin {
        workspace_id: member.workspace_id,
        person_id: member.person_id,
        home: found.map_err(|problem| build_home_error(problem, &address))?,
        login: BlogLogin {
            user: body.user.trim().to_string(),
            password: body.password.trim().to_string(),
        },
    };
    save_login(&state, new).await?;
    Ok(Json(build_blog_view(&state, &member).await?))
}

#[utoipa::path(delete, path = "/api/v1/blog", tag = "Blog", security(("api_key" = [])),
    responses((status = 204, description = "kilat deleted the login. The planned posts stay, for you to post by hand")))]
pub async fn delete_blog(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let service = state.marketing.blog.find_service()?;
    service.delete_login(member.workspace_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
