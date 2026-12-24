use kilat_core::adapter::surreal::{SurrealConfig, SurrealStore, SurrealTenantRepository};
use kilat_core::domain::entity::TenantPlan;
use kilat_core::domain::port::TenantRepository;
use uuid::Uuid;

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

#[tokio::test]
async fn saves_and_finds_tenants() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenants = SurrealTenantRepository::new(store);
    let tenant = tenants
        .create("a@test.dev", TenantPlan::Pro)
        .await
        .expect("Could not create the tenant.");
    let found = tenants
        .find_by_api_key(&tenant.api_key)
        .await
        .expect("Could not find the tenant.");
    assert_eq!(found.map(|row| row.id), Some(tenant.id));
    tenants
        .set_limits(tenant.id, 99, 3)
        .await
        .expect("Could not set the tenant limits.");
    let updated = tenants
        .find_by_id(tenant.id)
        .await
        .expect("Could not find the tenant.")
        .expect("The saved tenant is missing.");
    assert_eq!(updated.rate_limit_rpm, 99);
    let duplicate = tenants.create("a@test.dev", TenantPlan::Free).await;
    assert!(duplicate.is_err());
    assert!(tenants.set_active(Uuid::new_v4(), false).await.is_err());
}
