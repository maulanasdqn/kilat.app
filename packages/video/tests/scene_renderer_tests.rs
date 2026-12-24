use kilat_core::domain::error::DomainError;
use kilat_core::domain::scene::Scene;
use kilat_core::domain::scene_port::{ScenePicture, SceneRendering};
use kilat_video::scene_renderer::SceneRenderer;

fn build_picture() -> Vec<u8> {
    let picture = image::RgbImage::from_fn(300, 200, |across, down| {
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
    let rows = [("Fresh {beans}", Some(build_picture())), ("Try one", None)];
    let mut rows = rows.map(|(words, picture)| ScenePicture {
        scene: Scene::build(words, None),
        picture,
    });
    let bytes = renderer.render_scenes(&rows).await;
    let bytes = bytes.expect("The video did not render.");
    assert_eq!(bytes.get(4..8), Some(b"ftyp".as_slice()));
    rows[0].picture = Some(b"no picture".to_vec());
    let broken = renderer.render_scenes(&rows).await;
    assert!(matches!(broken, Err(DomainError::InvalidInput(_))));
}

#[tokio::test]
async fn find_missing_program() {
    assert!(!SceneRenderer::new("no-such-program").has_program().await);
}
