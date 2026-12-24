use chrono::{Duration, Utc};

use super::*;

#[test]
fn build_common_niches() {
    let types = [
        "Serum", "Toner", "Serum", "", "Mask", "Serum", "Toner", "Balm",
    ];
    assert_eq!(build_niches(types.into_iter()), ["Serum", "Toner", "Balm"]);
}

#[test]
fn find_first_launch() {
    let first = Utc::now() - Duration::days(400);
    let launches = [Utc::now(), first, Utc::now() - Duration::days(3)];
    assert_eq!(find_opened_at(launches.into_iter()), Some(first));
}
