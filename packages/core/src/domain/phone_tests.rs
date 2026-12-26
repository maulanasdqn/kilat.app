use super::*;

#[test]
fn accept_known_services() {
    let known = [
        "https://fcm.googleapis.com/fcm/send/abc",
        "https://updates.push.services.mozilla.com/wpush/v2/abc",
        "https://web.push.apple.com/QGu",
        "https://wns2-db5p.notify.windows.com/w/?token=a",
    ];
    assert!(known.into_iter().all(is_known_service));
}

#[test]
fn reject_other_addresses() {
    let others = [
        "http://fcm.googleapis.com/fcm/send/abc",
        "https://fcm.googleapis.com.example.com/a",
        "https://notfcm.googleapis.com/a",
        "https://fcm.googleapis.com:8443/a",
        "https://user@fcm.googleapis.com/a",
        "https://localhost/a",
        "https://10.0.0.1/a",
        "words",
    ];
    assert!(!others.into_iter().any(is_known_service));
}
