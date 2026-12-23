use super::*;

fn build_folder(id: &str) -> Folder {
    Folder {
        id: id.into(),
        name: id.into(),
        bookmark_count: 0,
    }
}

#[test]
fn active_folder_is_the_chosen_one() {
    let folders = [build_folder("a"), build_folder("b")];
    assert_eq!(
        find_active_folder(&folders, Some("b")).map(|folder| folder.id),
        Some("b".into())
    );
}

#[test]
fn active_folder_falls_back_to_the_first() {
    let folders = [build_folder("a"), build_folder("b")];
    assert_eq!(
        find_active_folder(&folders, Some("gone")).map(|folder| folder.id),
        Some("a".into())
    );
    assert_eq!(find_active_folder(&[], None), None);
}
