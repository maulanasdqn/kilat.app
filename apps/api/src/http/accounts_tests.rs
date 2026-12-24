use super::*;

#[test]
fn reads_the_team_list() {
    let emails = read_team_emails(" Ana@Example.com ,, bo@example.com");
    assert_eq!(emails.len(), 2);
    assert!(emails.contains("ana@example.com"));
    assert!(read_team_emails("").is_empty());
}
