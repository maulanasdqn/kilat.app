use std::collections::HashMap;

use super::*;

const CONFIG: &str = include_str!("../../../../deploy/k8s/config.yaml");

fn read_config(changes: &[(&str, &str)]) -> Option<PublicPlans> {
    let lines = CONFIG
        .lines()
        .filter_map(|line| line.trim().split_once(": "));
    let mut values: HashMap<&str, &str> = lines
        .map(|(name, value)| (name, value.trim_matches('"')))
        .collect();
    values.extend(changes.iter().copied());
    read_public_plans(|name| values.get(name).map(ToString::to_string))
}

#[test]
fn read_prices_of_server() {
    let open = [("PLANS_OPEN", "true"), ("PAYMENTS", "stripe")];
    let plans = read_config(&open).expect("The server has no prices.");
    assert_eq!(plans.trial_days, 14);
    let posts: Vec<i64> = plans.offers.iter().map(|offer| offer.posts).collect();
    assert_eq!(posts, [27, 67]);
}

#[test]
fn hide_closed_prices() {
    assert_eq!(
        read_config(&[("PLANS_OPEN", "true"), ("PAYMENTS", "closed")]),
        None
    );
    assert_eq!(
        read_config(&[("PLANS_OPEN", "false"), ("PAYMENTS", "stripe")]),
        None
    );
    let changes = [
        ("PLANS_OPEN", "true"),
        ("PAYMENTS", "stripe"),
        ("PRO_CENTS", ""),
    ];
    assert_eq!(read_config(&changes), None);
}
