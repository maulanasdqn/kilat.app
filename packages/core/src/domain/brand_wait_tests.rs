use super::*;

fn read_time(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn build_turn(id: u128, posts: i64, waits_from: Option<&str>) -> BrandTurn {
    BrandTurn {
        id: Uuid::from_u128(id),
        posts,
        waits_from: waits_from.map(read_time),
    }
}

fn build_rules(max: i64) -> WaitRules {
    WaitRules {
        max,
        from: read_time("2027-01-24T12:00:00Z"),
        now: read_time("2027-01-10T12:00:00Z"),
    }
}

fn list_open(waits: &[BrandWait]) -> Vec<u128> {
    let open = waits.iter().filter(|wait| wait.waits_from.is_none());
    open.map(|wait| wait.id.as_u128()).collect()
}

#[test]
fn open_busy_brand() {
    let turns = [
        build_turn(1, 2, None),
        build_turn(2, 6, None),
        build_turn(3, 0, None),
    ];
    let waits = build_waits(&turns, None, build_rules(1));
    assert_eq!(list_open(&waits), [2]);
    assert_eq!(waits[1].waits_from, Some(build_rules(1).from));
    let waits = build_waits(&turns, Some(Uuid::from_u128(3)), build_rules(2));
    assert_eq!(list_open(&waits), [3, 2]);
    assert_eq!(
        list_open(&build_waits(&turns, None, build_rules(4))).len(),
        3
    );
    assert_eq!(
        list_open(&build_waits(&turns, None, build_rules(0))).len(),
        1
    );
}

#[test]
fn restore_saved_choice() {
    let old = "2027-01-02T12:00:00Z";
    let turns = [build_turn(1, 9, Some(old)), build_turn(2, 0, None)];
    let waits = build_waits(&turns, None, build_rules(1));
    assert_eq!(list_open(&waits), [2]);
    assert_eq!(waits[1].waits_from, Some(read_time(old)));
}

#[test]
fn close_choice_later() {
    let now = read_time("2027-01-10T12:00:00Z");
    let find = |from| find_choice_start(&[build_turn(1, 0, from), build_turn(2, 0, None)], now);
    assert_eq!(find(None), None);
    assert!(find(Some("2027-01-24T12:00:00Z")).is_some());
    assert!(find(Some("2027-01-10T08:00:00Z")).is_some());
    assert_eq!(find(Some("2027-01-09T11:00:00Z")), None);
}

#[test]
fn start_month() {
    let now = read_time("2027-01-10T12:00:00Z");
    assert_eq!(find_month_start(now), read_time("2027-01-01T00:00:00Z"));
}
