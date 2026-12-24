use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_api::http::accounts::{build_tries_window, read_team_emails, AccountState};
use kilat_core::adapter::disk_mail::DiskMailer;
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealStore};
use kilat_core::application::account_service::{AccountPorts, AccountService};
use kilat_core::domain::port::TenantRepository;
use uuid::Uuid;

use crate::env_or;

const DEFAULT_SITE_URL: &str = "http://localhost:8080";
const DEFAULT_MAIL_DIR: &str = "./mail";

async fn find_catalog_id(tenants: &dyn TenantRepository) -> Result<Option<Uuid>> {
    let key = env_or("CATALOG_API_KEY", "");
    if key.is_empty() {
        tracing::warn!("CATALOG_API_KEY is not set. People with an account see no ads.");
        return Ok(None);
    }
    let found = tenants.find_by_api_key(&key).await?;
    let tenant = found.context("No tenant has the key in CATALOG_API_KEY.")?;
    Ok(Some(tenant.id))
}

pub async fn build_account_state(
    store: &SurrealStore,
    tenants: &dyn TenantRepository,
) -> Result<AccountState> {
    let service = AccountService::build(AccountPorts {
        accounts: Arc::new(SurrealAccountRepository::new(store.clone())),
        mailer: Arc::new(DiskMailer::new(env_or("MAIL_DIR", DEFAULT_MAIL_DIR).into())),
        site_url: env_or("SITE_URL", DEFAULT_SITE_URL),
    })?;
    Ok(AccountState {
        service: Arc::new(service),
        catalog_id: find_catalog_id(tenants).await?,
        team_emails: read_team_emails(&env_or("STAFF_EMAILS", "")),
        is_sign_up_open: env_or("SIGN_UP_OPEN", "false")
            .parse()
            .context("SIGN_UP_OPEN must be true or false")?,
        tries: build_tries_window(),
    })
}
