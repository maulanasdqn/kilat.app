use chrono::TimeZone;

use super::*;

const BODY: &str = r#"{"id":"evt_1"}"#;
const TIME: i64 = 1_800_000_000;

fn get_moment(later: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(TIME + later, 0).unwrap()
}

#[test]
fn accept_own_signature() {
    let header = build_signature((BODY, TIME), "whsec_a").unwrap();
    assert!(is_signed((BODY, &header), "whsec_a", get_moment(10)));
    let two = format!("{header},v1=00ff,v0=zz");
    assert!(is_signed((BODY, &two), "whsec_a", get_moment(300)));
}

#[test]
fn reject_other_signatures() {
    let header = build_signature((BODY, TIME), "whsec_a").unwrap();
    assert!(!is_signed((BODY, &header), "whsec_b", get_moment(0)));
    assert!(!is_signed(("{}", &header), "whsec_a", get_moment(0)));
    assert!(!is_signed((BODY, &header), "whsec_a", get_moment(301)));
    for broken in ["", "t=1", "v1=aa", "t=x,v1=aa", "t=1800000000,v1=é1"] {
        assert!(!is_signed((BODY, broken), "whsec_a", get_moment(0)));
    }
}
