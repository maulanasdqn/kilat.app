use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_api::http::accounts::{build_tries_window, read_team_emails, AccountState};
use kilat_api::http::phone_routes::PhoneState;
use kilat_core::adapter::disk_mail::DiskMailer;
use kilat_core::adapter::phone::{build_sender_key, WebPhoneSender};
use kilat_core::adapter::smtp_mail::SmtpMailer;
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealCustomerRepository, SurrealMoveRepository, SurrealStore,
};
use kilat_core::application::account_service::{AccountPorts, AccountService};
use kilat_core::domain::mail_port::Mailer;
use kilat_core::domain::phone::PhoneRepository;
use kilat_core::domain::port::TenantRepository;
use kilat_core::infrastructure::secret_box::SecretBox;
use uuid::Uuid;

use crate::discord_setup::build_discord;
use crate::get_env_or;

pub const DEFAULT_SITE_URL: &str = "http://localhost:8080";
const DEFAULT_MAIL_DIR: &str = "./mail";

async fn find_catalog_id(tenants: &dyn TenantRepository) -> Result<Option<Uuid>> {
    let key = get_env_or("CATALOG_API_KEY", "");
    if key.is_empty() {
        tracing::warn!("CATALOG_API_KEY is not set. People with an account see no ads.");
        return Ok(None);
    }
    let found = tenants.find_by_api_key(&key).await?;
    let tenant = found.context("No tenant has the key in CATALOG_API_KEY.")?;
    Ok(Some(tenant.id))
}

fn build_mailer() -> Result<Arc<dyn Mailer>> {
    let smtp_url = get_env_or("SMTP_URL", "");
    if smtp_url.is_empty() {
        tracing::warn!("SMTP_URL is not set. The API writes each email to a file in MAIL_DIR.");
        let folder = get_env_or("MAIL_DIR", DEFAULT_MAIL_DIR);
        return Ok(Arc::new(DiskMailer::new(folder.into())));
    }
    let sender = std::env::var("MAIL_FROM").context("Set MAIL_FROM together with SMTP_URL.")?;
    let mailer = SmtpMailer::build(&smtp_url, &sender)?;
    Ok(Arc::new(mailer))
}

fn build_secrets() -> Result<Option<SecretBox>> {
    let key = get_env_or("BLOG_KEY", "");
    if key.is_empty() {
        return Ok(None);
    }
    Ok(Some(SecretBox::new(&key)?))
}

async fn build_phones(phones: Arc<dyn PhoneRepository>, site_url: &str) -> Result<PhoneState> {
    let key = phones.save_sender_key(&build_sender_key()?).await?;
    let sender = WebPhoneSender::build(&key, site_url)?;
    let sender = Arc::new(sender.use_test_service(&get_env_or("PHONE_TEST_SERVICE", "")));
    Ok(PhoneState { phones, sender })
}

pub async fn build_account_state(
    store: &SurrealStore,
    tenants: &dyn TenantRepository,
) -> Result<AccountState> {
    let accounts = Arc::new(SurrealAccountRepository::new(store.clone()));
    let site_url = get_env_or("SITE_URL", DEFAULT_SITE_URL);
    let service = AccountService::build(AccountPorts {
        accounts: accounts.clone(),
        mailer: build_mailer()?,
        site_url: site_url.clone(),
    })?;
    Ok(AccountState {
        service: Arc::new(service.use_secrets(build_secrets()?)),
        mails: accounts.clone(),
        phones: build_phones(accounts.clone(), &site_url).await?,
        discord: build_discord(accounts.clone(), &site_url)?,
        devices: accounts.clone(),
        brands: accounts.clone(),
        removals: accounts.clone(),
        guests: accounts.clone(),
        launches: accounts.clone(),
        customers: Arc::new(SurrealCustomerRepository::new(store.clone())),
        waits: accounts,
        moves: Arc::new(SurrealMoveRepository::new(store.clone())),
        support_email: Some(get_env_or("SUPPORT_EMAIL", "")).filter(|email| !email.is_empty()),
        catalog_id: find_catalog_id(tenants).await?,
        team_emails: read_team_emails(&get_env_or("STAFF_EMAILS", "")),
        is_sign_up_open: get_env_or("SIGN_UP_OPEN", "false")
            .parse()
            .context("SIGN_UP_OPEN must be true or false")?,
        is_launch_open: get_env_or("LAUNCH_LIST_OPEN", "false")
            .parse()
            .context("LAUNCH_LIST_OPEN must be true or false")?,
        has_mail: !get_env_or("SMTP_URL", "").is_empty(),
        tries: build_tries_window(),
    })
}
