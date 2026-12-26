use std::sync::Arc;

use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, SET_COOKIE, USER_AGENT};
use axum::http::{Method, Request, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use kilat_api::http::accounts::{build_tries_window, read_team_emails, AccountState};
use kilat_api::http::phone_routes::PhoneState;
use kilat_api::http::{build_router, marketing::MarketingState, AppState};
use kilat_core::adapter::memory::{MemoryAccountRepository, MemoryMailer, MemoryMoveRepository};
use kilat_core::application::account_service::{AccountPorts, AccountService};
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_port::ShopRepository;
use kilat_core::domain::source_search::{SearchOutcome, SearchTopic, PERSON_PRIORITY};
use kilat_core::infrastructure::secret_box::SecretBox;

use super::{
    build_job_state, build_marketing_state, marketing_world::save_catalog_ad, test_tenant,
    MockJobRepository, MockTenantRepository,
};

pub const PASSWORD: &str = "coffee beans";
pub const TEAM_EMAIL: &str = "team@example.com";

pub fn build_accounts(mailer: Arc<MemoryMailer>, catalog_id: Option<Uuid>) -> AccountState {
    build_people((Arc::default(), Arc::default()), (mailer, catalog_id))
}

fn build_people(
    (accounts, moves): (Arc<MemoryAccountRepository>, Arc<MemoryMoveRepository>),
    (mailer, catalog_id): (Arc<MemoryMailer>, Option<Uuid>),
) -> AccountState {
    let service = AccountService::build(AccountPorts {
        accounts: accounts.clone(),
        mailer,
        site_url: "https://kilat.test".into(),
    })
    .unwrap();
    let secrets = SecretBox::new(&STANDARD.encode([7; 32])).unwrap();
    AccountState {
        service: Arc::new(service.use_secrets(Some(secrets))),
        mails: accounts.clone(),
        phones: PhoneState {
            phones: accounts.clone(),
            sender: accounts.clone(),
        },
        devices: accounts.clone(),
        brands: accounts.clone(),
        removals: accounts.clone(),
        waits: accounts,
        moves,
        support_email: Some("help@example.com".to_string()),
        catalog_id,
        team_emails: read_team_emails(TEAM_EMAIL),
        is_sign_up_open: true,
        has_mail: true,
        tries: build_tries_window(),
    }
}

pub struct AccountWorld {
    pub state: Arc<AppState>,
    pub mailer: Arc<MemoryMailer>,
    pub people: Arc<MemoryAccountRepository>,
    pub moves: Arc<MemoryMoveRepository>,
    pub jobs: Arc<MockJobRepository>,
    pub shops: Arc<dyn ShopRepository>,
    searches: Arc<dyn SearchRepository>,
    catalog_id: Uuid,
    pub shop: Shop,
    pub ad: Ad,
}

pub struct Answer {
    pub status: StatusCode,
    pub cookie: Option<String>,
    pub json: Value,
}

async fn save_catalog_shop(
    shops: &Arc<dyn ShopRepository>,
    tenant_id: Uuid,
    (domain, name): (&str, &str),
) -> Shop {
    let row = json!({ "source": "shopify", "domain": domain, "name": name, "currency": "USD" });
    let draft: ShopDraft = serde_json::from_value(row).unwrap();
    shops.save_shop(tenant_id, &draft).await.unwrap()
}

impl AccountWorld {
    pub async fn build() -> Self {
        Self::build_with(true).await
    }

    pub async fn build_with(is_share_open: bool) -> Self {
        let mut marketing = build_marketing_state();
        marketing.boards.is_share_open = is_share_open;
        Self::build_with_people(marketing, Arc::default()).await
    }

    pub async fn build_with_people(
        marketing: MarketingState,
        people: Arc<MemoryAccountRepository>,
    ) -> Self {
        let tenant = test_tenant();
        let mailer = Arc::new(MemoryMailer::default());
        let ad = save_catalog_ad(&marketing, tenant.id).await;
        let shop = save_catalog_shop(&marketing.shops, tenant.id, ("glow.com", "Glow")).await;
        let catalog_id = tenant.id;
        let moves = Arc::new(MemoryMoveRepository::default());
        let accounts = build_people(
            (people.clone(), moves.clone()),
            (mailer.clone(), Some(tenant.id)),
        );
        let tenants = Arc::new(MockTenantRepository::with_tenant(tenant));
        let jobs = Arc::new(MockJobRepository::new());
        let state = build_job_state(jobs.clone(), (tenants, marketing, accounts));
        Self {
            mailer,
            people,
            moves,
            jobs,
            shops: state.marketing.shops.clone(),
            searches: state.marketing.brand_state.searches.clone(),
            catalog_id,
            shop,
            ad,
            state,
        }
    }

    pub async fn send(&self, call: (Method, &str), cookie: Option<&str>, body: Value) -> Answer {
        let mut request = Request::builder()
            .method(call.0)
            .uri(format!("/api/v1{}", call.1))
            .header(CONTENT_TYPE, "application/json")
            .header(USER_AGENT, "Mozilla/5.0 (Windows NT 10.0) Chrome/143.0");
        if let Some(cookie) = cookie {
            request = request.header("cookie", cookie);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let app = build_router(self.state.clone());
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let cookie = response
            .headers()
            .get(SET_COOKIE)
            .and_then(|line| line.to_str().ok())
            .and_then(|line| line.split(';').next().map(str::to_string));
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        Answer {
            status,
            cookie,
            json: super::read_answer(&bytes).unwrap_or(Value::Null),
        }
    }

    pub async fn create_person_session(&self, email: &str) -> String {
        let body = json!({ "email": email, "password": PASSWORD });
        let answer = self.send((Method::POST, "/account"), None, body).await;
        assert_eq!(answer.status, StatusCode::CREATED);
        answer.cookie.unwrap()
    }

    pub async fn accept_email_link(&self, email: &str, cookie: &str) -> Value {
        let body = json!({ "token": self.read_token(email) });
        let call = (Method::POST, "/account/confirmation");
        let answer = self.send(call, Some(cookie), body).await;
        assert_eq!(answer.status, StatusCode::OK);
        answer.json
    }

    pub async fn save_shop(&self, domain: &str) -> Shop {
        save_catalog_shop(&self.shops, self.catalog_id, (domain, domain)).await
    }

    pub async fn save_shop_read(&self, domain: &str, outcome: &SearchOutcome) {
        let (searches, catalog_id) = (&self.searches, self.catalog_id);
        let topic = SearchTopic::build("shopify", domain, None);
        let deleted = searches.delete_search(catalog_id, &topic).await;
        deleted.expect("Could not delete the search.");
        let started = searches.try_start_search(catalog_id, (&topic, PERSON_PRIORITY));
        assert!(started.await.expect("The search did not start."));
        let job_id = Uuid::new_v4();
        let saved = searches.save_search_job(catalog_id, (&topic, job_id)).await;
        saved.expect("Could not save the job.");
        let saved = searches.save_outcome(job_id, outcome).await;
        saved.expect("Could not save the outcome.");
    }

    pub async fn read_domains(&self) -> String {
        let request = Request::builder()
            .uri("/api/v1/shops/tracked/domains")
            .header("x-api-key", "sk_test_key_123")
            .body(Body::empty())
            .expect("The request is not valid.");
        let response = build_router(self.state.clone()).oneshot(request).await;
        let body = response.expect("The app did not answer.").into_body();
        let bytes = body.collect().await.expect("The body is not there.");
        String::from_utf8_lossy(&bytes.to_bytes()).into_owned()
    }

    pub fn read_token(&self, email: &str) -> String {
        let mails = self.mailer.list_mails();
        let mail = mails.iter().rev().find(|mail| mail.to == email).unwrap();
        let (_, rest) = mail.text.split_once("?token=").unwrap();
        rest.split_whitespace().next().unwrap().to_string()
    }
}
