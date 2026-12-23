use chrono::{Duration, Utc};

use super::*;

#[test]
fn niches_keep_the_most_common_types() {
    let types = [
        "Serum", "Toner", "Serum", "", "Mask", "Serum", "Toner", "Balm",
    ];
    assert_eq!(build_niches(types.into_iter()), ["Serum", "Toner", "Balm"]);
}

#[test]
fn opened_at_is_the_first_launch() {
    let first = Utc::now() - Duration::days(400);
    let launches = [Utc::now(), first, Utc::now() - Duration::days(3)];
    assert_eq!(find_opened_at(launches.into_iter()), Some(first));
}
