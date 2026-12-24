use super::*;

#[test]
fn validate_trims_folder_name() {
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
fn validate_rejects_empty_names() {
    assert!(validate_folder_draft(&FolderDraft { name: " ".into() }).is_err());
    assert!(validate_folder_draft(&FolderDraft {
        name: "x".repeat(61)
    })
    .is_err());
}
