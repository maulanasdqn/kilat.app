use super::*;

#[test]
fn build_picture_with_edge() -> Result<(), DomainError> {
    let picture = build_code_picture("kilat")?;
    assert_eq!(picture.size, 29);
    assert!(picture.path.starts_with("M4 4h1v1h-1zM5 4h1v1h-1z"));
    assert!(!picture.path.contains("M3 "));
    Ok(())
}
