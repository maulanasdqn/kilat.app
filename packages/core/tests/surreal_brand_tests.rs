use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdSort, AdvertiserFilter, AdvertiserSort};
use kilat_core::domain::brand_follow::BrandScope;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::shop::{Shop, ShopDraft, ShopReader};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

const ADS: [(&str, Option<&str>); 6] = [
    ("Harbor Roast", Some("https://www.harbor.example/beans")),
    ("HARBOR ROAST", Some("https://instagram.example/harbor")),
    ("Harbor Roast", None),
    ("Harbor Roast", Some("https://boats.example/sail")),
    ("Maya Eats", Some("https://harbor.example/gift")),
    ("Maya Eats", None),
];

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

fn build_ad(handle: usize, brand: &str, landing: Option<&str>) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{handle}"),
        title: format!("Ad {handle}"),
        brand: Some(brand.into()),
        body: None,
        landing_url: landing.map(str::to_string),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: None,
        started_at: None,
        platforms: Vec::new(),
        call_to_action: None,
        last_shown_at: None,
        countries: Vec::new(),
    }
}

fn build_shop(domain: &str, name: &str) -> ShopDraft {
    ShopDraft {
        source: "shopify".into(),
        domain: domain.into(),
        name: name.into(),
        currency: "USD".into(),
        country: None,
        description: None,
        product_count: None,
        ship_country_count: None,
        niches: Vec::new(),
        opened_at: None,
        stack: None,
    }
}

async fn count_ads(
    ads: &SurrealMarketingRepository,
    tenant_id: Uuid,
    (brand, domain): (Option<&str>, Option<&str>),
) -> i64 {
    let filter = AdFilter {
        list: build_list(),
        sort: AdSort::Running,
        media: AdMedia::All,
        domain: domain.map(str::to_string),
        brand: brand.map(str::to_string),
        min_days: None,
        shop_domains: None,
        product: None,
        countries: Vec::new(),
        fit: None,
    };
    let page = ads.list_ads(tenant_id, &filter).await;
    page.expect("The list failed.").total
}

async fn save_harbor_shops(shops: &SurrealShopRepository, tenant_id: Uuid) -> Shop {
    let harbor = build_shop("www.harbor.example", "Harbor Roast");
    let harbor = shops.save_shop(tenant_id, &harbor).await;
    let harbor = harbor.expect("The shop save failed.");
    let boats = build_shop("boats.example", "Harbor Boats");
    let boats = shops.save_shop(tenant_id, &boats).await;
    boats.expect("The shop save failed.");
    harbor
}

async fn save_all_ads(ads: &SurrealMarketingRepository, tenant_id: Uuid) {
    for (handle, (brand, landing)) in ADS.into_iter().enumerate() {
        let draft = build_ad(handle, brand, landing);
        let saved = ads.save_ad(tenant_id, &draft).await;
        saved.expect("The ad save failed.");
    }
}

#[tokio::test]
async fn count_brand_equals_list() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let shops = SurrealShopRepository::new(store.clone());
    let harbor = save_harbor_shops(&shops, tenant_id).await;
    let ads = SurrealMarketingRepository::new(store);
    save_all_ads(&ads, tenant_id).await;
    let reader = ShopReader::build_single(tenant_id);
    let summary = shops.find_shop_summary(reader, harbor.id).await;
    let summary = summary.expect("The read failed.");
    assert_eq!(summary.and_then(|row| row.ad_count), Some(4));
    let filter = AdvertiserFilter {
        list: build_list(),
        sort: AdvertiserSort::Ads,
        countries: Vec::new(),
        scope: BrandScope::default(),
    };
    let brands = ads.list_advertisers(tenant_id, &filter).await;
    let brands = brands.expect("The brands failed.");
    let harbor_row = brands.items.iter().find(|row| row.brand == "Harbor Roast");
    assert_eq!(harbor_row.map(|row| row.ad_count), Some(4));
    assert_eq!(
        count_ads(&ads, tenant_id, (Some("harbor roast"), None)).await,
        4
    );
    assert_eq!(
        count_ads(&ads, tenant_id, (None, Some("harbor.example"))).await,
        4
    );
    assert_eq!(
        count_ads(&ads, tenant_id, (Some("Maya Eats"), None)).await,
        2
    );
    assert_eq!(count_ads(&ads, tenant_id, (Some("Nobody"), None)).await, 0);
}

#[tokio::test]
async fn find_ads_of_word() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let ads = SurrealMarketingRepository::new(store);
    let draft = build_ad(1, "Harbor Roast", None);
    let saved = ads.save_ad(tenant_id, &draft).await;
    let saved = saved.expect("The ad did not save.");
    let word = ads
        .save_found_word(tenant_id, &[saved.id], "coffee grinder")
        .await;
    word.expect("The word did not save.");
    ads.save_ad(tenant_id, &draft)
        .await
        .expect("The second save failed.");
    for (search, count) in [("Coffee  GRINDER", 1), ("grinder", 0), ("harbor", 1)] {
        let list = ListFilter {
            search: Some(search.into()),
            ..build_list()
        };
        let page = ads
            .list_ads(tenant_id, &AdFilter::build_default(list))
            .await;
        assert_eq!(page.expect("The list failed.").total, count, "{search}");
    }
}
