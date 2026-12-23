use uuid::Uuid;

use super::*;

fn build_bookmark(title: &str) -> BookmarkDraft {
    BookmarkDraft {
        kind: BookmarkKind::Shop,
        target_id: Uuid::new_v4(),
        title: title.into(),
        image_url: None,
        link: None,
    }
}

#[test]
fn folder_name_is_trimmed() {
    let draft = FolderDraft {
        name: "  Skincare  ".into(),
    };
    assert_eq!(
        validate_folder_draft(&draft)
            .expect("Name was rejected.")
            .name,
        "Skincare"
    );
}

#[test]
fn empty_names_fail() {
    assert!(validate_folder_draft(&FolderDraft { name: " ".into() }).is_err());
    assert!(validate_folder_draft(&FolderDraft {
        name: "x".repeat(61)
    })
    .is_err());
    assert!(validate_bookmark_draft(&build_bookmark("")).is_err());
}

#[test]
fn bookmark_title_is_trimmed() {
    let saved =
        validate_bookmark_draft(&build_bookmark(" Glossier ")).expect("Title was rejected.");
    assert_eq!(saved.title, "Glossier");
}
