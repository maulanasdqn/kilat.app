use super::ByteRange;

#[test]
fn read_byte_ranges() {
    let rows = [
        (None, ByteRange::Full),
        (Some("bytes=0-1"), ByteRange::Part(0, 1)),
        (Some("bytes=2-"), ByteRange::Part(2, 9)),
        (Some("bytes=4-99"), ByteRange::Part(4, 9)),
        (Some("bytes=-3"), ByteRange::Part(7, 9)),
        (Some("bytes=-30"), ByteRange::Part(0, 9)),
        (Some("bytes=10-"), ByteRange::Wrong),
        (Some("bytes=5-2"), ByteRange::Wrong),
        (Some("bytes=0-1,4-5"), ByteRange::Full),
        (Some("rows=1-2"), ByteRange::Full),
        (Some("bytes=a-b"), ByteRange::Full),
    ];
    for (header, wanted) in rows {
        assert_eq!(ByteRange::parse(header, 10), wanted, "{header:?}");
    }
    assert_eq!(ByteRange::parse(Some("bytes=0-"), 0), ByteRange::Wrong);
}
