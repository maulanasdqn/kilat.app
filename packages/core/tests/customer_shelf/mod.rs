use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealCustomerRepository, SurrealStore};
use kilat_core::domain::ai_cost::{AiCost, AiTask, AiWork};
use kilat_core::domain::customer::OwnTeam;
use serde_json::json;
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
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

const SAVE_ACCOUNT: &str = "
    CREATE type::record('tenants', <uuid>$id) SET email = $email, api_key = $email,
        created_at = <datetime>$day;
    CREATE type::record('people', <uuid>$id) SET email = $email, confirmed_at = time::now(),
        created_at = <datetime>$day;
    CREATE memberships SET person_id = <string>$id, tenant_id = <string>$id, role = 'owner',
        created_at = <datetime>$day;";
const SAVE_BRAND: &str = "
    CREATE type::record('tenants', <uuid>$brand) SET account_id = $id, email = $brand,
        api_key = $brand, created_at = time::now();
    CREATE type::record('brands', $brand) SET step = 'done';";
const SAVE_POST: &str = "CREATE posts SET workspace_id = $id, state = 'ready', \
    created_at = <datetime>$day, plan = $plan, posted = []";
const SAVE_PAID: &str = "
    UPSERT type::record('credit_periods', $id) SET plan = 'pro', ends_at = time::now();
    CREATE type::record('subscriptions', $id) SET plan = 'pro', status = 'active',
        created_at = <datetime>$day, ends_at = time::now() + 9d;";

pub struct Shelf {
    pub store: SurrealStore,
    pub day: DateTime<Utc>,
}

impl Shelf {
    pub async fn save_account(&self, name: &str) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        let email = format!("{name}@example.com");
        let vars = json!({ "id": id, "email": email, "day": self.day });
        self.store.run(SAVE_ACCOUNT, vars).await?;
        Ok(id)
    }

    pub async fn save_brand(&self, id: Uuid) -> anyhow::Result<Uuid> {
        let brand = Uuid::new_v4();
        let vars = json!({ "id": id, "brand": brand });
        self.store.run(SAVE_BRAND, vars).await?;
        Ok(brand)
    }

    pub async fn save_post(&self, id: Uuid, is_planned: bool) -> anyhow::Result<()> {
        let plan = is_planned.then(|| json!({ "places": ["instagram"] }));
        let vars = json!({ "id": id, "day": self.day, "plan": plan });
        Ok(self.store.run(SAVE_POST, vars).await?)
    }

    pub async fn save_paid(&self, id: Uuid) -> anyhow::Result<()> {
        let vars = json!({ "id": id, "day": self.day });
        Ok(self.store.run(SAVE_PAID, vars).await?)
    }
}

pub fn build_cost(workspace_id: Option<Uuid>, dollars: f64) -> AiCost {
    let task = AiTask {
        work: AiWork::Post,
        workspace_id,
    };
    AiCost { task, dollars }
}

pub async fn build_shelf() -> Option<(Shelf, SurrealCustomerRepository)> {
    let store = connect_store().await?;
    let day = Utc::now() - Duration::hours(1);
    let customers = SurrealCustomerRepository::new(store.clone());
    Some((Shelf { store, day }, customers))
}

pub fn build_team() -> OwnTeam {
    OwnTeam {
        emails: vec!["team@example.com".to_string()],
        catalog_id: Some(Uuid::new_v4()),
    }
}
