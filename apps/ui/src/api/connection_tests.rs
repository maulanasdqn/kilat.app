use super::*;

#[test]
fn wait_longer_each_time() {
    let waits: Vec<u32> = (0..6).map(get_wait_millis).collect();
    assert_eq!(waits, [2_000, 5_000, 10_000, 30_000, 30_000, 30_000]);
}

#[test]
fn use_old_answer() {
    save_signed_in(true);
    assert_eq!(find_old_answer("/shops"), None);
    save_answer("/shops", "[1]");
    let count = get_old_count();
    assert_eq!(find_old_answer("/shops").as_deref(), Some("[1]"));
    assert_eq!(get_old_count(), count + 1);
    save_signed_in(false);
    save_answer("/shops", "[2]");
    assert_eq!(find_old_answer("/shops"), None);
}
