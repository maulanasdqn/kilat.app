use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::early::use_page_api;
use crate::api::post_list_types::PostList;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::frame::TEXT_LINK;
use crate::views::landing::ShopAddress;
use crate::views::market::use_market;
use crate::views::market::Market;
use crate::views::market::BRAND_PATH;

static IS_PAUSED: GlobalSignal<bool> = Signal::global(|| false);
static WANTED_START: GlobalSignal<ShopAddress> = Signal::global(|| ShopAddress::Empty);

#[derive(Clone, Copy, PartialEq)]
pub struct Setup {
    pub brand: Signal<Option<Brand>>,
    pub step: Signal<SetupStep>,
    pub error: Signal<Option<ApiError>>,
    pub is_first: Signal<bool>,
    pub has_work: Signal<bool>,
    market: Market,
}

impl Setup {
    pub fn open(mut self, brand: Brand) {
        self.step.set(brand.details.step);
        self.market.chosen.set(Some(brand.countries.clone()));
        self.brand.set(Some(brand));
    }

    pub fn has_site_read(&self) -> bool {
        let brand = self.brand.peek();
        brand.as_ref().is_some_and(|row| row.site_read.is_some())
    }

    pub fn find_site_address(&self) -> String {
        let brand = self.brand.peek();
        let read = brand.as_ref().and_then(|row| row.site_read.as_ref());
        read.map(|read| read.address.clone()).unwrap_or_default()
    }

    pub fn find_used_brand(&self) -> Option<BrandDetails> {
        let brand = self.brand.peek();
        let details = brand.as_ref().map(|row| row.details.clone());
        details.filter(|_| *self.has_work.peek())
    }

    pub async fn save_step(self, step: SetupStep, draft: BrandDetails) -> Result<(), ApiError> {
        let details = BrandDetails { step, ..draft };
        let brand = update_json::<_, Brand>("/brand", &details).await?;
        self.open(brand);
        Ok(())
    }
}

pub fn save_wanted_start(start: ShopAddress) {
    *WANTED_START.write() = start;
}

pub fn take_wanted_start() -> ShopAddress {
    std::mem::replace(&mut *WANTED_START.write(), ShopAddress::Empty)
}

async fn has_post() -> bool {
    let found = fetch_json::<PostList>("/posts/groups?group=all&max=1").await;
    found.map_or(true, |found| found.counts.count_all() > 0)
}

pub fn install_setup() -> Setup {
    let market = use_market();
    let mut setup = use_context_provider(|| Setup {
        brand: Signal::new(None),
        step: Signal::new(SetupStep::Start),
        error: Signal::new(None),
        is_first: Signal::new(false),
        has_work: Signal::new(false),
        market,
    });
    use_hook(move || {
        spawn(async move {
            match fetch_json::<Brand>("/brand").await {
                Ok(brand) => {
                    let is_open = brand.details.step != SetupStep::Done;
                    if is_open {
                        setup.is_first.set(true);
                        setup.open(brand);
                        setup.has_work.set(has_post().await);
                    } else {
                        setup.is_first.set(!has_post().await);
                        setup.has_work.set(true);
                        setup.open(brand);
                    }
                }
                Err(error) => setup.error.set(Some(error)),
            }
        })
    });
    setup
}

pub fn use_setup() -> Setup {
    use_context::<Setup>()
}

pub fn is_setup_open(step: SetupStep) -> bool {
    matches!(step, SetupStep::Check | SetupStep::Rivals) && !IS_PAUSED()
}

#[component]
pub fn ShowPauseLink() -> Element {
    let navigator = use_navigator();
    let pause = move |_| {
        *IS_PAUSED.write() = true;
        navigator.push(Route::Dashboard {});
    };
    rsx! {
        button { r#type: "button", class: TEXT_LINK, onclick: pause, "I will do this later" }
    }
}

#[component]
pub fn ShowSetupStart() -> Element {
    let brand = use_page_api::<Brand>(|| BRAND_PATH.to_string());
    let details = match &*brand.read() {
        Some(Ok(brand)) => brand.details.clone(),
        _ => return rsx! {},
    };
    rsx! { ShowSetupCard { step: details.step, is_told: details.is_told() } }
}

#[component]
pub fn ShowSetupCard(step: SetupStep, is_told: bool) -> Element {
    let label = match step {
        SetupStep::Done => return rsx! {},
        SetupStep::Start => "Start with my website",
        SetupStep::Check | SetupStep::Rivals => "Go on with my brand",
    };
    let line = if is_told {
        "Tell us what you sell, and we pick three ads to learn from"
    } else {
        "We read your website and pick three ads to learn from"
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-bold text-foreground", "See the ads that fit your brand" }
                p { class: "text-base text-muted-foreground", "{line}" }
            }
            Link { to: Route::Welcome {}, class: "inline-flex h-12 items-center gap-2 rounded-lg bg-primary px-5 text-base font-semibold text-primary-foreground hover:bg-primary/85",
                "{label}"
                ShowIcon { name: IconName::ArrowRight, class: "size-4" }
            }
        }
    }
}
