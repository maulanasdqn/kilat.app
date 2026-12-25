use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

fn is_public_v4(address: Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    let is_shared = first == 100 && (64..=127).contains(&second);
    let is_test = first == 198 && (18..=19).contains(&second);
    let is_service = first == 192 && second == 0 && third == 0;
    let is_closed = address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_documentation()
        || address.is_multicast();
    !(is_closed || is_shared || is_test || is_service || first == 0 || first >= 240)
}

fn find_inner_v4(address: Ipv6Addr) -> Option<Ipv4Addr> {
    let parts = address.segments();
    let build = |high: u16, low: u16| Ipv4Addr::from((u32::from(high) << 16) | u32::from(low));
    match parts {
        [0x0064, 0xff9b, 0, 0, 0, 0, high, low] | [0x2002, high, low, ..] => Some(build(high, low)),
        _ => None,
    }
}

fn is_public_v6(address: Ipv6Addr) -> bool {
    if let Some(inner) = find_inner_v4(address) {
        return is_public_v4(inner);
    }
    let first = address.segments()[0];
    (first & 0xe000) == 0x2000 && first != 0x2002
}

pub fn is_public_address(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => is_public_v6(address),
    }
}

#[cfg(test)]
#[path = "public_address_tests.rs"]
mod tests;
