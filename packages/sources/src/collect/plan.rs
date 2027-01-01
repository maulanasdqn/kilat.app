use kilat_core::domain::entity::{ProfileStrategy, ProxyStrategy, ScrapeJobRequest, WorkflowStep};
use kilat_core::domain::port::Result;

use super::{
    facebook_page, find_ad_country, google_ads, lazada, meta_ads, shopify, tiktok_profile,
    tokopedia, CollectRequest, CollectSource, PAGE_SETTLE_MS,
};

const SCRIPT_NAME: &str = "script";

pub(super) struct SourcePlan {
    pub(super) url: String,
    pub(super) script: Option<String>,
    pub(super) wait_for_api: Option<&'static str>,
}

pub(super) fn build_page_request(plan: SourcePlan) -> ScrapeJobRequest {
    ScrapeJobRequest {
        url: plan.url,
        extract: Vec::new(),
        script: plan.script,
        wait_for_api: plan.wait_for_api.map(str::to_string),
        workflow: Vec::new(),
        screenshot: false,
        include_html: false,
        wait_ms: PAGE_SETTLE_MS,
        headful: false,
        geo: None,
        proxy_strategy: ProxyStrategy::default(),
        profile_strategy: ProfileStrategy::default(),
    }
}

fn build_account_plan(source: CollectSource, query: &str) -> Result<SourcePlan> {
    if source == CollectSource::TiktokProfile {
        return Ok(SourcePlan {
            url: tiktok_profile::build_url(query)?,
            script: Some(tiktok_profile::SCRIPT.to_string()),
            wait_for_api: Some(tiktok_profile::API_PART),
        });
    }
    Ok(SourcePlan {
        url: facebook_page::build_url(query)?,
        script: Some(facebook_page::SCRIPT.to_string()),
        wait_for_api: None,
    })
}

pub(super) fn build_plan(request: &CollectRequest, query: &str) -> Result<SourcePlan> {
    let plan = match request.source {
        CollectSource::MetaAds => SourcePlan {
            url: meta_ads::build_url(query, find_ad_country(request)?)?,
            script: Some(meta_ads::build_script(false)),
            wait_for_api: None,
        },
        CollectSource::MetaPage => SourcePlan {
            url: meta_ads::build_page_url(query, find_ad_country(request)?)?,
            script: Some(meta_ads::build_script(true)),
            wait_for_api: None,
        },
        CollectSource::FacebookPage | CollectSource::TiktokProfile => {
            build_account_plan(request.source, query)?
        }
        CollectSource::GoogleAds => SourcePlan {
            url: google_ads::build_url(query, find_ad_country(request)?)?,
            script: None,
            wait_for_api: Some(google_ads::API_PART),
        },
        CollectSource::Tokopedia => SourcePlan {
            url: tokopedia::build_url(query)?,
            script: None,
            wait_for_api: Some(tokopedia::API_PART),
        },
        CollectSource::Lazada => SourcePlan {
            url: lazada::build_url(query)?,
            script: Some(lazada::SCRIPT.to_string()),
            wait_for_api: None,
        },
        CollectSource::Shopify => SourcePlan {
            url: shopify::build_url(query)?,
            script: Some(shopify::build_script(request.is_full)),
            wait_for_api: None,
        },
    };
    Ok(plan)
}

pub(super) fn build_long_script(page: ScrapeJobRequest, seconds: u32) -> ScrapeJobRequest {
    let Some(code) = page.script.clone() else {
        return page;
    };
    let step = WorkflowStep::Script {
        name: SCRIPT_NAME.to_string(),
        code,
        timeout_seconds: Some(seconds),
    };
    ScrapeJobRequest {
        script: None,
        workflow: vec![step],
        ..page
    }
}
