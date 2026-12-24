mod ad_shelf;

use ad_shelf::{build_ad, build_running, connect_shelf};
use kilat_core::adapter::surreal::SurrealBrandRepository;
use kilat_core::domain::ad_list::{AdFilter, AdvertiserFilter};
use kilat_core::domain::brand_follow::{BrandFollows, BrandScope};
use kilat_core::domain::brand_profile::BrandRepository;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;

fn build_country_filter(code: &str) -> AdFilter {
    AdFilter {
        countries: vec![code.to_string()],
        ..build_running()
    }
}

fn build_country_ad(handle: usize, code: &str) -> AdDraft {
    AdDraft {
        countries: vec![code.to_string()],
        ..build_ad("harbor", handle, &format!("Roast number {handle}"))
    }
}

#[tokio::test]
async fn keeps_one_ad_with_two_countries() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    for draft in [
        build_country_ad(1, "US"),
        build_country_ad(1, "DE"),
        build_country_ad(2, "ID"),
    ] {
        shelf.save(&draft).await;
    }
    for code in ["US", "DE"] {
        let page = shelf.list(build_country_filter(code)).await;
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].details.countries, ["US", "DE"]);
    }
    assert_eq!(shelf.list(build_country_filter("FR")).await.total, 0);
    assert_eq!(shelf.list(build_running()).await.total, 2);
}

#[tokio::test]
async fn marks_old_ads_as_indonesian() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let address = "https://google.example/creative/1";
    let google = AdDraft {
        source: "google_ads".into(),
        source_url: format!("{address}?region=ID"),
        ..build_ad("mill", 1, "")
    };
    shelf.save(&google).await;
    shelf.change("UPDATE ads UNSET countries").await;
    for _ in 0..2 {
        let saved = shelf.store.save_schema().await;
        saved.expect("The schema did not save. Read the SurrealDB error.");
    }
    let again = AdDraft {
        source_url: address.to_string(),
        countries: vec!["US".into()],
        ..google
    };
    shelf.save(&again).await;
    let page = shelf.list(build_country_filter("ID")).await;
    assert_eq!((page.total, page.items[0].version_count), (1, 1));
    assert_eq!(page.items[0].details.countries, ["ID", "US"]);
}

#[tokio::test]
async fn keeps_the_countries_of_each_workspace() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(shelf.store.clone());
    let id = shelf.tenant_id;
    let countries = vec!["US".to_string(), "DE".to_string()];
    let saved = brands.save_countries(id, &countries).await;
    saved.expect("The countries did not save. Read the SurrealDB error.");
    let mine = brands.find_brand(id).await;
    let mine = mine.expect("The brand did not load. Read the SurrealDB error.");
    assert_eq!(mine.countries, countries);
    let other = brands.find_brand(uuid::Uuid::new_v4()).await;
    let other = other.expect("The brand did not load. Read the SurrealDB error.");
    assert!(other.countries.is_empty());
}

#[tokio::test]
async fn follows_a_brand_by_its_name() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(shelf.store.clone());
    let id = shelf.tenant_id;
    for name in ["Mill Lane", " mill lane", "Pine"] {
        let saved = brands.save_followed_name(id, name).await;
        saved.expect("The follow did not save. Read the SurrealDB error.");
    }
    let removed = brands.delete_followed_name(id, "PINE").await;
    removed.expect("The follow did not go. Read the SurrealDB error.");
    let names = brands.list_followed_names(id).await;
    let names = names.expect("The follows did not load. Read the SurrealDB error.");
    assert_eq!(names, [" mill lane"]);
}

#[tokio::test]
async fn lists_the_other_brands_of_one_country() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    for (brand, code) in [("Harbor", "US"), ("Pine", "US"), ("Batik", "ID")] {
        let draft = AdDraft {
            brand: Some(brand.to_string()),
            countries: vec![code.to_string()],
            ..build_ad(&brand.to_lowercase(), 1, brand)
        };
        shelf.save(&draft).await;
    }
    let follows = BrandFollows {
        shop_ids: Vec::new(),
        names: vec!["harbor".into()],
    };
    let filter = AdvertiserFilter {
        countries: vec!["US".into()],
        scope: BrandScope::Except(follows),
        ..AdvertiserFilter::build_default(build_running().list)
    };
    let page = shelf.ads.list_advertisers(shelf.tenant_id, &filter).await;
    let page = page.expect("The brands did not load. Read the SurrealDB error.");
    assert_eq!((page.total, page.items[0].brand.as_str()), (1, "Pine"));
}
