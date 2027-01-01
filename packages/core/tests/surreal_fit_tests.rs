mod ad_shelf;

use ad_shelf::{build_ad, build_running, connect_shelf};
use kilat_core::adapter::surreal::{save_missing_types, SurrealBrandRepository};
use kilat_core::domain::ad_fit::{AdFit, HiddenAd};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::brand_profile::{BrandDetails, BrandRepository, SetupStep};
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::post_language::BrandWriting;
use kilat_core::domain::product_type::TypeMatcher;
use uuid::Uuid;

async fn list_brands(shelf: &ad_shelf::AdShelf, fit: AdFit) -> Vec<String> {
    let filter = AdFilter {
        fit: Some(fit),
        ..build_running()
    };
    let page = shelf.list(filter).await;
    let brands = page.items.into_iter().filter_map(|ad| ad.details.brand);
    let mut brands: Vec<String> = brands.collect();
    brands.sort();
    brands
}

async fn save_four(shelf: &ad_shelf::AdShelf) {
    for (brand, body) in [
        ("harbor", "Whole bean coffee for home"),
        ("lounge", "The softest bean bag chair"),
        ("hive", "Beekeeping suits for summer"),
        ("gayo", "Biji kopi dari Aceh"),
    ] {
        let draft = AdDraft {
            title: brand.to_string(),
            ..build_ad(brand, 1, body)
        };
        shelf.save(&draft).await;
    }
}

#[tokio::test]
async fn find_ads_by_type() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_four(&shelf).await;
    let coffee = AdFit::build_types(&TypeMatcher::build(&["Coffee beans".into()]));
    assert_eq!(list_brands(&shelf, coffee).await, ["gayo", "harbor"]);
    let suits = AdFit::build_types(&TypeMatcher::build(&[
        "Honey jar".into(),
        "Beekeeping suit".into(),
    ]));
    assert_eq!(list_brands(&shelf, suits).await, ["hive"]);
    let named = AdFit::build_brands(&[" Lounge".into()]);
    assert_eq!(list_brands(&shelf, named).await, ["lounge"]);
    let types = shelf.ads.list_ad_types(shelf.tenant_id, &[]).await;
    assert_eq!(
        types.expect("The test found no types. Check the test setup."),
        ["Coffee beans"]
    );
}

#[tokio::test]
async fn save_types_old_ads() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_four(&shelf).await;
    shelf
        .update("UPDATE ads UNSET product_types, types_version")
        .await;
    let coffee = || AdFit::build_types(&TypeMatcher::build(&["Coffee beans".into()]));
    assert!(list_brands(&shelf, coffee()).await.is_empty());
    let saved = save_missing_types(&shelf.store).await;
    assert_eq!(saved.expect("The types did not save."), 4);
    assert_eq!(list_brands(&shelf, coffee()).await, ["gayo", "harbor"]);
    let again = save_missing_types(&shelf.store).await;
    assert_eq!(again.expect("The types did not save."), 0);
}

#[tokio::test]
async fn save_brand_with_countries() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(shelf.store.clone());
    let id = shelf.tenant_id;
    let codes = ["US".to_string()];
    brands
        .save_countries(id, &codes)
        .await
        .expect("The test found no countries. Check the test setup.");
    let details = BrandDetails {
        step: SetupStep::Check,
        name: "Northbeam".into(),
        colors: vec!["#7a3b12".into()],
        ..BrandDetails::default()
    };
    brands
        .save_details(id, &details)
        .await
        .expect("The test found no brand. Check the test setup.");
    brands
        .add_site_read(id)
        .await
        .expect("The test found no count. Check the test setup.");
    let found = brands
        .find_brand(id)
        .await
        .expect("The test found no brand. Check the test setup.");
    assert_eq!(found.details, details);
    assert_eq!((found.countries, found.site_reads), (codes.to_vec(), 1));
}

#[tokio::test]
async fn save_writing_language() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(shelf.store.clone());
    let writing = BrandWriting {
        language: "es".into(),
        asked: vec!["US".into()],
    };
    let saved = brands.save_writing(shelf.tenant_id, &writing).await;
    saved.expect("The language did not save.");
    let codes = ["US".to_string(), "DE".to_string()];
    let saved = brands.save_ship_countries(shelf.tenant_id, &codes).await;
    saved.expect("The countries did not save.");
    let found = brands.find_brand(shelf.tenant_id).await;
    let found = found.expect("The brand did not load.");
    assert_eq!(
        (found.writing, found.ship_countries),
        (Some(writing), codes.to_vec())
    );
}

#[tokio::test]
async fn save_hidden_ad_once() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(shelf.store.clone());
    let hidden = HiddenAd {
        ad_id: Uuid::new_v4(),
        brand: "Pine".into(),
        product_type: None,
    };
    for _ in 0..2 {
        let saved = brands.save_hidden_ad(shelf.tenant_id, &hidden).await;
        saved.expect("The ad did not save.");
    }
    let found = brands.list_hidden_ads(shelf.tenant_id).await;
    assert_eq!(found.expect("No hidden ads."), [hidden]);
}
