use kilat_core::adapter::media_setup::build_disk_store;

use super::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nabc";
const CLIP: &[u8] = b"\0\0\0\x18ftypmp42abc";

fn build_folder() -> PathBuf {
    let name = format!("kilat-move-{}", uuid::Uuid::new_v4());
    let folder = std::env::temp_dir().join(name);
    let work = folder.join("files/content/one");
    std::fs::create_dir_all(&work).expect("The folder is new.");
    let files: [(&str, &[u8]); 4] = [
        ("a.png", PNG),
        ("b.mp4", CLIP),
        ("logo.svg", b"<svg/>"),
        ("logo.svg.png", PNG),
    ];
    for (name, bytes) in files {
        std::fs::write(work.join(name), bytes).expect("The file is new.");
    }
    folder
}

#[tokio::test]
async fn move_pictures_and_clips() {
    let folder = build_folder();
    let media = build_disk_store(folder.join("media"));
    let mover = FileMover::new(folder.join("files"), media.clone());
    let keys = [
        "content/one/a.png",
        "content/one/b.mp4",
        "content/one/logo.svg",
        "content/one/lost.png",
        "../files/content/one/a.png",
    ];
    let files = mover.move_files(&keys).await.expect("The files moved.");
    assert_eq!(files.len(), 3);
    assert_eq!(files[keys[0]].name, "picture.png");
    assert_eq!(files[keys[2]].name, "picture.png");
    let clip = &files[keys[1]];
    assert!(!clip.is_picture());
    let saved = media.find_object(&clip.key).await;
    let saved = saved.expect("The clip loads.").expect("The clip moved.");
    assert_eq!(
        (saved.bytes.as_slice(), saved.content_type.as_str()),
        (CLIP, "video/mp4")
    );
    std::fs::remove_dir_all(folder).expect("The folder is there.");
}
