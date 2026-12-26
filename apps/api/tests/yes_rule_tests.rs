#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::yes_world::{build_path, YesWorld, EDITOR, OWNER};
use serde_json::{json, Value};

async fn create_own(team: &YesWorld) -> Value {
    let world = &team.world;
    let post = world.create_post(json!({ "idea": "Own beans" })).await;
    let path = build_path(&post, "words");
    let words = json!({ "first_line": "Own beans.", "text": "Ours do.", "last_line": "" });
    world.send((Method::PUT, path.as_str()), words).await;
    let plan =
        json!({ "places": ["instagram"], "time_zone": "UTC", "time": { "kind": "tomorrow" } });
    world.update_post(&post, ("plan", plan)).await.json
}

#[tokio::test]
async fn send_note_to_changer() {
    let team = YesWorld::build().await;
    let planned = create_own(&team).await;
    assert_eq!(planned["yes_step"], "free");
    let changed = team.write_words(&planned, "The editor writes.").await;
    assert_eq!(changed["yes_step"], "waits");
    let asked = team.list_asked().await["posts"][0].clone();
    assert_eq!(
        (&asked["planner"], &asked["maker"]),
        (&json!(OWNER), &json!(EDITOR))
    );
    assert_eq!(asked["is_yours"], true);
    let mails = team.send_mails(15).await;
    assert!(mails[0].text.contains("tess@example.com changed it for"));
    team.send_wish(&changed, "Say the price").await;
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, EDITOR));
    let changed = team.write_words(&planned, "We roast on Monday.").await;
    let given = team.save_yes(&changed).await.json;
    assert_eq!(given["plan"]["planned_by"], planned["plan"]["planned_by"]);
}

#[tokio::test]
async fn wait_with_older_posts() {
    let team = YesWorld::build().await;
    team.save_rule(false).await;
    let older = team.create_asked().await;
    assert_eq!(older["yes_step"], "free");
    create_own(&team).await;
    team.save_rule(true).await;
    let asked = team.list_asked().await;
    let ids = asked["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["post"]["id"]);
    assert_eq!(ids.collect::<Vec<_>>(), [&older["id"]]);
    team.save_yes(&asked["posts"][0]["post"]).await;
    team.save_rule(true).await;
    assert_eq!(team.list_asked().await["posts"], json!([]));
}
