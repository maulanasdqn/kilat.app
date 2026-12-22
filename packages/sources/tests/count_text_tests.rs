use kilat_sources::collect::count_text::{parse_rating, parse_rupiah, parse_sold_count};

#[test]
fn reads_tokopedia_sold_labels() {
    assert_eq!(parse_sold_count("40+ terjual"), Some(40));
    assert_eq!(parse_sold_count("1rb+ terjual"), Some(1_000));
    assert_eq!(parse_sold_count("10 rb+ terjual"), Some(10_000));
    assert_eq!(parse_sold_count("2,5rb terjual"), Some(2_500));
    assert_eq!(parse_sold_count("1jt+ terjual"), Some(1_000_000));
}

#[test]
fn reads_lazada_sold_labels() {
    assert_eq!(parse_sold_count("17.3K sold"), Some(17_300));
    assert_eq!(parse_sold_count("712 sold"), Some(712));
    assert_eq!(parse_sold_count("1.234 sold"), Some(1_234));
}

#[test]
fn leaves_out_text_without_number() {
    assert_eq!(parse_sold_count("terjual"), None);
    assert_eq!(parse_rupiah("Gratis"), None);
}

#[test]
fn reads_rupiah_prices() {
    assert_eq!(parse_rupiah("Rp188.500"), Some(188_500));
    assert_eq!(parse_rupiah("Rp10.000 - Rp20.000"), Some(10_000));
}

#[test]
fn leaves_out_zero_rating() {
    assert_eq!(parse_rating("4.9"), Some(4.9));
    assert_eq!(parse_rating("0"), None);
    assert_eq!(parse_rating(""), None);
}
