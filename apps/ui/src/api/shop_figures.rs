use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct SocialLink {
    pub network: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct SiteStack {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub apps: Vec<String>,
    #[serde(default)]
    pub pixels: Vec<String>,
    #[serde(default)]
    pub socials: Vec<SocialLink>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AdWeek {
    pub week_start: String,
    pub live_count: i64,
    pub started_count: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LaunchWeek {
    pub week_start: String,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PriceSpread {
    pub lowest: i64,
    pub highest: i64,
    pub average: i64,
    pub priced_count: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct ShopFigures {
    #[serde(default)]
    pub ad_weeks: Vec<AdWeek>,
    #[serde(default)]
    pub ads_since: Option<String>,
    #[serde(default)]
    pub launch_weeks: Vec<LaunchWeek>,
    #[serde(default)]
    pub prices: Option<PriceSpread>,
    #[serde(default)]
    pub ad_countries: Vec<CountryCount>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CountryCount {
    pub country: String,
    pub ad_count: i64,
}
