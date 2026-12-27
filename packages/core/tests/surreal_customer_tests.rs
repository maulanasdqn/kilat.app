mod customer_shelf;

use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::SurrealAccountRepository;
use kilat_core::domain::ai_cost::AiCostRepository;
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::customer::{
    count_steps, find_biggest_loss, CustomerRepository, CustomerStep, OwnTeam,
};
use kilat_core::domain::device::DeviceRepository;
use serde_json::json;

use customer_shelf::{build_cost, build_shelf, build_team};

#[tokio::test]
async fn count_each_step() -> anyhow::Result<()> {
    let Some((shelf, customers)) = build_shelf().await else {
        return Ok(());
    };
    let day = shelf.day;
    shelf.save_account("start").await?;
    for (name, steps) in [("brand", 1), ("post", 2), ("plan", 3), ("paid", 4)] {
        let id = shelf.save_account(name).await?;
        for brand in [shelf.save_brand(id).await?, shelf.save_brand(id).await?] {
            if steps > 1 {
                shelf.save_post(brand, steps > 2).await?;
            }
        }
        if steps > 3 {
            shelf.save_paid(id).await?;
        }
    }
    let span = (day - Duration::days(1), day + Duration::minutes(1));
    let team = OwnTeam::default();
    let found = customers.list_new_accounts(&team, span).await?;
    let steps = count_steps(&found);
    let counts: Vec<usize> = steps.iter().map(|row| row.count).collect();
    assert_eq!(counts, [5, 4, 3, 2, 1]);
    let loss = find_biggest_loss(&steps).map(|loss| loss.step);
    assert_eq!(loss, Some(CustomerStep::SignedUp));
    let is_start = |email: &String| email == "start@example.com";
    let start = found
        .iter()
        .find(|row| row.email.as_ref().is_some_and(is_start));
    let start = start.map(|row| (row.seen_at, row.trial_ends_at));
    assert_eq!(start, Some((None, None)));
    let later = (span.1, span.1 + Duration::days(1));
    assert!(customers.list_new_accounts(&team, later).await?.is_empty());
    let plans = customers.list_customer_plans(&team).await?;
    assert_eq!((plans.len(), plans[0].plan), (1, PlanKind::Pro));
    assert!(plans[0].is_open_at(Utc::now()));
    Ok(())
}

#[tokio::test]
async fn hide_team_and_moved() -> anyhow::Result<()> {
    let Some((shelf, customers)) = build_shelf().await else {
        return Ok(());
    };
    let day = shelf.day;
    let ours = shelf.save_account("team").await?;
    let our_brand = shelf.save_brand(ours).await?;
    shelf.save_post(our_brand, true).await?;
    shelf.save_paid(ours).await?;
    let moved = shelf.save_account("moved").await?;
    let query = "CREATE type::record('moves', $id) SET moved_at = time::now();
        CREATE sessions SET person_id = $id, created_at = time::now() - 3d, seen_at = time::now();";
    shelf.store.run(query, json!({ "id": moved })).await?;
    let team = build_team();
    let span = (day - Duration::days(1), Utc::now() + Duration::hours(1));
    assert_eq!(customers.find_first_account(&team).await?, None);
    assert!(customers.list_new_accounts(&team, span).await?.is_empty());
    assert!(customers.list_customer_plans(&team).await?.is_empty());
    let work = customers.load_month_work(&team, span).await?;
    assert_eq!((work.posts, work.ai_dollars), (0, None));
    Ok(())
}

#[tokio::test]
async fn add_cost_to_month() -> anyhow::Result<()> {
    let Some((shelf, customers)) = build_shelf().await else {
        return Ok(());
    };
    let day = shelf.day;
    let team = build_team();
    let span = (day - Duration::days(1), Utc::now() + Duration::hours(1));
    let ours = shelf.save_account("team").await?;
    let our_brand = shelf.save_brand(ours).await?;
    let id = shelf.save_account("ana").await?;
    shelf.save_post(id, false).await?;
    let costs = [(Some(id), 0.25), (Some(our_brand), 4.0), (None, 0.5)];
    for (workspace_id, dollars) in costs {
        customers
            .save_cost(&build_cost(workspace_id, dollars))
            .await?;
    }
    let work = customers.load_month_work(&team, span).await?;
    assert_eq!((work.posts, work.ai_dollars), (1, Some(0.75)));
    let later = (span.1, span.1 + Duration::days(9));
    let work = customers.load_month_work(&team, later).await?;
    assert_eq!((work.posts, work.ai_dollars), (0, None));
    Ok(())
}

#[tokio::test]
async fn read_last_visit() -> anyhow::Result<()> {
    let Some((shelf, customers)) = build_shelf().await else {
        return Ok(());
    };
    let day = shelf.day;
    let team = build_team();
    let span = (day - Duration::days(1), Utc::now() + Duration::hours(1));
    let ours = shelf.save_account("team").await?;
    let id = shelf.save_account("ana").await?;
    let query =
        "CREATE sessions SET person_id = $id, token_hash = $id, created_at = <datetime>$day;
        CREATE type::record('credit_periods', $id) SET plan = 'trial', ends_at = <datetime>$day;";
    let vars = json!({ "id": id, "day": day });
    shelf.store.run(query, vars).await?;
    let query = "CREATE memberships SET person_id = $id, tenant_id = $brand, role = 'editor'";
    let vars = json!({ "id": ours, "brand": id });
    shelf.store.run(query, vars).await?;
    let first = customers.find_first_account(&team).await?;
    assert_eq!(first.map(|time| time.timestamp()), Some(day.timestamp()));
    let found = customers.list_new_accounts(&team, span).await?;
    assert_eq!(found.len(), 1);
    assert!(found[0].seen_at.is_some() && found[0].trial_ends_at.is_some());
    let accounts = SurrealAccountRepository::new(shelf.store.clone());
    accounts.save_device(&id.to_string(), "Phone").await?;
    let query =
        "DELETE sessions; UPDATE type::record('people', <uuid>$id) SET left_at = time::now()";
    shelf.store.run(query, json!({ "id": id })).await?;
    let found = customers.list_new_accounts(&team, span).await?;
    assert_eq!(found[0].email, None);
    assert!(found[0].seen_at.is_some_and(|time| time > day));
    Ok(())
}
