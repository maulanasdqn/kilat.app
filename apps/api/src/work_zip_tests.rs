use super::*;

#[test]
fn write_known_length() {
    let files = [("a/words.txt", "Fresh beans"), ("a/café.txt", "")];
    let day = "2026-12-27".parse().expect("The day is wrong.");
    let mut writer = ZipWriter::default();
    let mut bytes = Vec::new();
    for (name, text) in files {
        let part = writer.write_file((name, day), text.as_bytes());
        bytes.extend(part.expect("The file did not fit."));
    }
    bytes.extend(writer.write_end());
    let sizes = files.map(|(name, text)| (name, text.len() as u64));
    let total = count_zip_bytes(sizes.into_iter());
    assert_eq!(total.expect("The zip is too large."), bytes.len() as u64);
    assert_eq!(bytes.get(..4), Some(b"PK\x03\x04".as_slice()));
    let wanted = 0x5d9b_u16;
    assert_eq!(bytes.get(12..14), Some(wanted.to_le_bytes().as_slice()));
}

#[test]
fn reject_large_zip() {
    let files = [("a.mp4", 3_000_000_000), ("b.mp4", 3_000_000_000)];
    assert!(count_zip_bytes(files.into_iter()).is_err());
}
