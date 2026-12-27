use kilat_core::adapter::surreal::{SurrealBrandRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::brand_facts::BrandFacts;
use kilat_core::domain::brand_profile::{BrandDetails, BrandRepository};
use kilat_core::domain::brand_subject::SubjectWords;
use kilat_core::domain::port::Result;
use uuid::Uuid;

const PRICE: &str = "$4.99 a month";

fn build_config() -> Option<SurrealConfig> {
    Some(SurrealConfig {
        url: std::env::var("KILAT_TEST_SURREAL_URL").ok()?,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    })
}

#[tokio::test]
async fn move_old_price_once() -> Result<()> {
    let Some(config) = build_config() else {
        return Ok(());
    };
    let brands = SurrealBrandRepository::new(SurrealStore::connect(&config).await?);
    let id = Uuid::new_v4();
    let words = SubjectWords {
        text: "Our budget app".into(),
        price: PRICE.into(),
        example: String::new(),
    };
    brands.save_subject(id, &words).await?;
    let brands = SurrealBrandRepository::new(SurrealStore::connect(&config).await?);
    let brand = brands.find_brand(id).await?;
    assert_eq!(brand.details.facts.price, PRICE);
    assert_eq!(brand.subject.words.price, "");
    assert_eq!(brand.subject.words.text, "Our budget app");
    let facts = BrandFacts {
        others: vec!["Ready in five seconds".into()],
        ..BrandFacts::default()
    };
    let details = BrandDetails {
        facts: facts.clone(),
        ..brand.details
    };
    brands.save_details(id, &details).await?;
    let brands = SurrealBrandRepository::new(SurrealStore::connect(&config).await?);
    assert_eq!(brands.find_brand(id).await?.details.facts, facts);
    Ok(())
}
