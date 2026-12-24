use super::*;

fn build_video() -> SceneVideo {
    SceneVideo {
        post_id: Uuid::new_v4(),
        scenes: vec![Scene::build("Fresh beans", None)],
        updated_at: Utc::now(),
        post_words: None,
        file: None,
    }
}

#[test]
fn save_file_of_scenes() {
    let mut video = build_video();
    assert!(!video.has_file() && !video.is_file_current() && !video.has_picture());
    let mut file = VideoFile::build(&video, None);
    assert!(file.is_open());
    let end = file.build_end(Ok("videos/a.mp4".to_string()));
    file.state = end.state;
    file.key = end.key;
    video.file = Some(file);
    assert!(video.has_file() && video.is_file_current());
    video.scenes[0].seconds = 6;
    assert!(video.is_file_current());
    video.scenes[0].words = "Old beans".to_string();
    assert!(video.has_file() && !video.is_file_current());
}

#[test]
fn restore_old_file() {
    let mut video = build_video();
    let mut file = VideoFile::build(&video, None);
    file.key = Some("videos/a.mp4".to_string());
    video.file = Some(file);
    let next = VideoFile::build(&video, None);
    let end = next.build_end(Err("No".to_string()));
    assert_eq!(end.state, FileState::Failed);
    assert_eq!(end.key.as_deref(), Some("videos/a.mp4"));
}

#[test]
fn count_time_left() {
    let mut file = VideoFile::build(&build_video(), None);
    let now = file.asked_at;
    assert_eq!(file.count_seconds_left((None, 0), now), 60);
    assert_eq!(file.count_seconds_left((Some(20), 2), now), 60);
    file.started_at = Some(now - Duration::seconds(12));
    assert_eq!(file.count_seconds_left((Some(20), 0), now), 8);
    file.started_at = Some(now - Duration::seconds(50));
    assert_eq!(file.count_seconds_left((Some(20), 0), now), 5);
    file.state = FileState::Running;
    file.started_at = Some(now - Duration::seconds(120));
    assert_eq!(file.count_seconds_left((Some(20), 0), now), 320);
}
