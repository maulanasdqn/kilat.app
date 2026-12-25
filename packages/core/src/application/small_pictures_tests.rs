use image::{Rgb, RgbImage};

use super::*;
use crate::adapter::memory::MemoryMediaStore;

fn build_photo() -> MediaObject {
    let photo = RgbImage::from_fn(1000, 1000, |x, y| {
        let mix = x.wrapping_mul(31) ^ y.wrapping_mul(17);
        Rgb([mix, x, y].map(|part| u8::try_from(part % 256).unwrap_or_default()))
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    let _ = photo.write_to(&mut bytes, image::ImageFormat::Png);
    MediaObject {
        bytes: bytes.into_inner(),
        content_type: "image/png".into(),
    }
}

async fn save_test(bytes: MediaObject) -> Result<(Arc<MemoryMediaStore>, SmallPictures)> {
    let media = Arc::new(MemoryMediaStore::default());
    media.save_object("images/a", &bytes).await?;
    Ok((media.clone(), SmallPictures::new(media)))
}

#[tokio::test]
async fn build_and_save_once() -> Result<()> {
    let photo = build_photo();
    let (media, pictures) = save_test(photo.clone()).await?;
    let small = pictures
        .find_picture("images/a", PictureSize::Small)
        .await?;
    assert!(small
        .as_ref()
        .is_some_and(|small| small.bytes.len() < photo.bytes.len()));
    assert_eq!(media.find_object("small/a").await?, small);
    assert_eq!(
        pictures
            .find_picture("images/a", PictureSize::Small)
            .await?,
        small
    );
    assert_eq!(
        pictures
            .find_picture("images/b", PictureSize::Small)
            .await?,
        None
    );
    Ok(())
}

#[tokio::test]
async fn send_other_files_unchanged() -> Result<()> {
    let drawing = MediaObject {
        bytes: vec![b' '; SMALL_ENOUGH_BYTES + 1],
        content_type: "image/svg+xml".into(),
    };
    let (media, pictures) = save_test(drawing.clone()).await?;
    assert_eq!(
        pictures
            .find_picture("images/a", PictureSize::Small)
            .await?,
        Some(drawing.clone())
    );
    assert_eq!(media.find_object("small/a").await?, Some(drawing));
    Ok(())
}

#[tokio::test]
async fn send_little_files_unchanged() -> Result<()> {
    let icon = MediaObject {
        bytes: vec![1, 2, 3],
        content_type: "image/png".into(),
    };
    let (media, pictures) = save_test(icon.clone()).await?;
    assert_eq!(
        pictures
            .find_picture("images/a", PictureSize::Small)
            .await?,
        Some(icon)
    );
    assert_eq!(media.find_object("small/a").await?, None);
    Ok(())
}

#[tokio::test]
async fn build_square_of_photo() -> Result<()> {
    let photo = build_photo();
    let (media, pictures) = save_test(photo.clone()).await?;
    let square = pictures
        .find_picture("images/a", PictureSize::Square)
        .await?;
    assert_ne!(square.as_ref(), Some(&photo));
    assert_eq!(media.find_object("square/a").await?, square);
    assert_eq!(media.find_object("small/a").await?, None);
    Ok(())
}
