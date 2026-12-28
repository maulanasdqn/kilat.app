use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanKind {
    Trial,
    Starter,
    Pro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    HighPrice,
    LittleUse,
    WeakPosts,
    MissingPart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    Post,
    Video,
    Carousel,
    Article,
    Email,
    Look,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkCredits {
    pub work: WorkKind,
    pub count: i64,
    pub credits: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlanView {
    pub plan: PlanKind,
    pub ends_at: String,
    pub is_over: bool,
    pub granted: i64,
    #[serde(default)]
    pub used_before: i64,
    pub credits_left: i64,
    pub posts_left: i64,
    pub work: Vec<WorkCredits>,
    #[serde(default)]
    pub post_credits: i64,
    #[serde(default)]
    pub carousel_credits: i64,
    #[serde(default)]
    pub can_pay: bool,
    #[serde(default)]
    pub subscription: Option<PaidPlan>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingStatus {
    Active,
    PastDue,
    Ended,
    Incomplete,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PaidPlan {
    pub plan: PlanKind,
    pub status: BillingStatus,
    pub is_ending: bool,
    pub is_in_trial: bool,
    pub next_bill_at: String,
    pub next_bill_cents: i64,
    pub next_credits: i64,
    pub currency: String,
    pub card_end: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanOffer {
    pub plan: PlanKind,
    pub cents: i64,
    pub credits: i64,
    pub shops: i64,
    pub channels: i64,
    pub people: i64,
    pub brands: i64,
    pub posts: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AskedIdea {
    pub email: String,
    pub idea: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlanOffers {
    pub currency: String,
    pub offers: Vec<PlanOffer>,
    pub posts_made: i64,
    pub days: i64,
    pub advice: Option<PlanKind>,
    pub free_until: Option<String>,
    pub current: Option<PlanKind>,
    pub is_ending: bool,
    #[serde(default)]
    pub is_late: bool,
    #[serde(default)]
    pub last_plan: Option<PlanKind>,
    #[serde(default)]
    pub asked: Option<AskedIdea>,
    #[serde(default)]
    pub competitors: i64,
}

impl PlanOffers {
    pub fn has_more_brands(&self) -> bool {
        self.offers.iter().any(|offer| offer.brands > 1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanMove {
    pub plan: PlanKind,
    pub cents_today: i64,
    pub at: String,
    pub next_bill_at: String,
    pub is_now: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Invoice {
    pub number: Option<String>,
    pub created_at: String,
    pub cents: i64,
    pub currency: String,
    pub is_paid: bool,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LateBill {
    pub plan: PlanKind,
    pub cents: i64,
    pub currency: String,
    pub card_end: Option<String>,
    pub tried_at: String,
    pub next_try_at: Option<String>,
    pub stops_at: String,
    pub credits_left: i64,
    pub new_credits: i64,
    pub url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BillingPage {
    Card,
    Company,
}
