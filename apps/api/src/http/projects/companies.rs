pub mod add;
pub mod contact;
pub mod many;

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::Project;
use kilat_core::domain::project_card::ProjectCard;
use kilat_core::domain::project_port::CompanyKey;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_facts::ShopFacts;
use serde::Serialize;
use uuid::Uuid;

use super::get_repository;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::shops::find_owned_shop;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SalesProject {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub card_number: Option<i64>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SalesDesk {
    pub title: String,
    pub website: String,
    pub projects: Vec<SalesProject>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CompanyFacts {
    pub lines: Vec<String>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/shops/{id}/sales", get(get_sales).post(add::add_company))
        .route("/shops/{id}/sales/facts", get(get_facts))
        .route("/shops/{id}/sales/contact", post(contact::find_contact))
        .route("/projects/{id}/companies", post(many::add_companies))
        .route("/projects/{id}/companies/look", post(many::find_company))
}

async fn find_shop(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(ShopReader, Shop)> {
    let reader = member.build_reader()?;
    let shop = find_owned_shop(state, reader.catalog_id, id).await?;
    Ok((reader, shop))
}

fn build_key(shop: &Shop) -> CompanyKey {
    CompanyKey {
        shop_id: Some(shop.id),
        domain: shop.details.domain.clone(),
    }
}

#[utoipa::path(get, path = "/api/v1/shops/{id}/sales", tag = "Projects", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = SalesDesk, description = "The open sales projects, and the card of this shop in each one"),
              (status = 404, description = "Not found")))]
pub async fn get_sales(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SalesDesk>> {
    let (_, shop) = find_shop(&state, &member, id).await?;
    let repository = get_repository(&state);
    let sums = repository.list_projects(member.workspace_id).await?;
    let open: Vec<Project> = sums
        .into_iter()
        .map(|sum| sum.project)
        .filter(Project::is_open_sales)
        .collect();
    let cards = if open.is_empty() {
        Vec::new()
    } else {
        let key = build_key(&shop);
        repository
            .list_company_cards(member.workspace_id, &key)
            .await?
    };
    let build = |project: Project| SalesProject {
        card_number: find_number(&cards, project.id),
        status: project
            .find_first_status()
            .map(|status| status.name.clone())
            .unwrap_or_default(),
        id: project.id,
        name: project.name,
    };
    Ok(Json(SalesDesk {
        projects: open.into_iter().map(build).collect(),
        title: shop.details.name,
        website: shop.details.domain,
    }))
}

fn find_number(cards: &[ProjectCard], project_id: Uuid) -> Option<i64> {
    let mut cards = cards.iter();
    let card = cards.find(|card| card.project_id == project_id);
    card.map(|card| card.number)
}

async fn load_facts(
    state: &AppState,
    (reader, shop): (ShopReader, &Shop),
) -> Result<ShopFacts, DomainError> {
    let shops = &state.marketing.shops;
    let figures = shops.load_shop_figures(shop).await?;
    let summary = shops.find_shop_summary(reader, shop.id).await?;
    Ok(ShopFacts {
        ads: figures.recent_ads,
        product_count: shop.details.product_count.unwrap_or_default(),
        launch_count: summary.map(|row| row.launch_count).unwrap_or_default(),
    })
}

#[utoipa::path(get, path = "/api/v1/shops/{id}/sales/facts", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = CompanyFacts, description = "What kilat knows about this shop. This is the first note of the card"),
              (status = 404, description = "Not found")))]
pub async fn get_facts(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyFacts>> {
    let (reader, shop) = find_shop(&state, &member, id).await?;
    let facts = load_facts(&state, (reader, &shop)).await?;
    Ok(Json(CompanyFacts {
        lines: facts.list_lines(),
    }))
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    get_sales,
    get_facts,
    add::add_company,
    contact::find_contact,
    many::find_company,
    many::add_companies
))]
pub struct CompanyDoc;
