use std::time::Duration;

use anyhow::{anyhow, Context};
use async_trait::async_trait;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use crate::domain::discord::DiscordLogin;
use crate::domain::discord_call::read_discord_id;
use crate::domain::port::Result;

const TIMEOUT: Duration = Duration::from_secs(15);
const SCOPES: &str = "identify applications.commands";
const PERSON_INSTALL: &str = "1";

pub struct DiscordConfig {
    pub app_id: String,
    pub secret: String,
    pub page_url: String,
    pub api_url: String,
    pub back_url: String,
}

pub struct DiscordSite {
    config: DiscordConfig,
    page: Url,
    http: Client,
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: String,
}

impl DiscordSite {
    pub fn build(config: DiscordConfig) -> Result<Self> {
        let page = Url::parse(&config.page_url).context("DISCORD_PAGE_URL is not an address")?;
        let http = Client::builder().timeout(TIMEOUT).build();
        Ok(Self {
            page,
            http: http.context("Did not build the HTTP client for Discord")?,
            config,
        })
    }

    async fn load_token(&self, code: &str) -> Result<Option<String>> {
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", self.config.back_url.as_str()),
        ];
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(form)
            .finish();
        let (user, secret) = (&self.config.app_id, &self.config.secret);
        let request = self
            .http
            .post(format!("{}/oauth2/token", self.config.api_url))
            .basic_auth(user, Some(secret))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body);
        let answer = request.send().await.context("Discord did not answer")?;
        if answer.status() == StatusCode::BAD_REQUEST {
            return Ok(None);
        }
        if !answer.status().is_success() {
            return Err(anyhow!("Discord refused the login: {}", answer.status()).into());
        }
        let token: TokenAnswer = answer.json().await.context("Discord sent a bad token")?;
        Ok(Some(token.access_token))
    }
}

#[async_trait]
impl DiscordLogin for DiscordSite {
    fn build_page(&self, key: &str) -> String {
        let mut page = self.page.clone();
        page.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.config.app_id)
            .append_pair("scope", SCOPES)
            .append_pair("integration_type", PERSON_INSTALL)
            .append_pair("state", key)
            .append_pair("redirect_uri", &self.config.back_url);
        page.to_string()
    }

    async fn find_user(&self, code: &str) -> Result<Option<String>> {
        let Some(token) = self.load_token(code).await? else {
            return Ok(None);
        };
        let request = self
            .http
            .get(format!("{}/oauth2/@me", self.config.api_url))
            .bearer_auth(token);
        let answer = request.send().await.context("Discord did not answer")?;
        let answer = answer.error_for_status().context("Discord hid the user")?;
        let facts: Value = answer.json().await.context("Discord sent a bad user")?;
        let id = read_discord_id(&facts["user"]["id"]).context("Discord sent no user ID")?;
        Ok(Some(id.to_string()))
    }
}
