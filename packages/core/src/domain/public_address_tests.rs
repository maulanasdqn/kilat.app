use super::*;

#[test]
fn accept_public_addresses() {
    for text in [
        "93.184.216.34",
        "8.8.8.8",
        "2606:4700::1",
        "64:ff9b::808:808",
    ] {
        let address = text.parse().expect("The address is correct.");
        assert!(is_public_address(address), "{text}");
    }
}

#[test]
fn reject_private_addresses() {
    for text in [
        "10.0.0.1",
        "127.0.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "192.168.1.1",
        "172.16.0.9",
        "0.0.0.0",
        "255.255.255.255",
        "224.0.0.1",
        "198.18.0.1",
        "::1",
        "::",
        "fc00::1",
        "fe80::1",
        "::ffff:10.0.0.1",
        "64:ff9b::a00:1",
        "2002:a00:1::1",
    ] {
        let address = text.parse().expect("The address is correct.");
        assert!(!is_public_address(address), "{text}");
    }
}
