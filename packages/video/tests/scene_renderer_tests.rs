use kilat_core::domain::error::DomainError;
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::scene::Scene;
use kilat_core::domain::scene_port::{ScenePicture, SceneRendering};
use kilat_video::scene_renderer::SceneRenderer;

fn build_picture(width: u32, height: u32) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |across, down| {
        let light = u8::try_from((across + down) % 256).unwrap_or_default();
        image::Rgb([light, 90, 40])
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    let saved = picture.write_to(&mut bytes, image::ImageFormat::Png);
    saved.expect("The picture did not save.");
    bytes.into_inner()
}

#[tokio::test]
async fn render_scenes_to_file() {
    let renderer = SceneRenderer::new("ffmpeg");
    if !renderer.has_program().await {
        return;
    }
    let rows = [
        ("Fresh {beans}", Some(build_picture(300, 200))),
        ("In your cup", Some(build_picture(200, 400))),
        ("No photo", None),
        ("Try one", Some(build_picture(200, 200))),
    ];
    let brand = FileBrand {
        name: "Northbeam".to_string(),
        address: Some("northbeam.example".to_string()),
        color: Some([122, 74, 32]),
    };
    let mut rows = rows.map(|(words, picture)| ScenePicture {
        scene: Scene::build(words, None),
        picture,
    });
    let bytes = renderer.render_scenes(&rows, Some(&brand)).await;
    let bytes = bytes.expect("The video did not render.");
    assert_eq!(bytes.get(4..8), Some(b"ftyp".as_slice()));
    if let Ok(path) = std::env::var("KILAT_TEST_VIDEO") {
        std::fs::write(path, &bytes).expect("The video did not save.");
    }
    rows[0].picture = Some(b"no picture".to_vec());
    let broken = renderer.render_scenes(&rows, Some(&brand)).await;
    assert!(matches!(broken, Err(DomainError::InvalidInput(_))));
}

#[tokio::test]
async fn find_missing_program() {
    assert!(!SceneRenderer::new("no-such-program").has_program().await);
}
