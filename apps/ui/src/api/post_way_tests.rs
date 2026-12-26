use super::*;

#[test]
fn build_paths_of_link() {
    let own = PostWay::default();
    assert_eq!(own.build_video_path("a1"), "/api/v1/posts/a1/video/file");
    assert_eq!(own.build_work_path("a1", 2), "/api/v1/posts/a1/files/2");
    let link = PostWay {
        code: Some("c0de".to_string()),
        brand_name: None,
    };
    assert_eq!(
        link.build_video_path("a1"),
        "/api/v1/yes/video/a1?code=c0de"
    );
    assert_eq!(
        link.build_work_path("a1", 2),
        "/api/v1/yes/files/a1/2?code=c0de"
    );
}
