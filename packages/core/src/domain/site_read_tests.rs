use super::*;

#[test]
fn show_lost_read() {
    let now = Utc::now();
    let mut read = SiteRead::build("shop.example");
    assert!(read.is_running(now) && read.find_problem(now).is_none());
    read.started_at = now - Duration::minutes(3);
    assert!(!read.is_running(now));
    assert_eq!(read.find_problem(now).as_deref(), Some(MISSING_SITE));
    read.started_at = now;
    read.problem = Some("The address is wrong.".into());
    assert_eq!(
        read.find_problem(now).as_deref(),
        Some("The address is wrong.")
    );
}
