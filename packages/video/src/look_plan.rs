use kilat_core::domain::file_brand::FileBrand;
use kilat_core::infrastructure::picture_size::PictureShape;

use crate::scene_look::{PhotoBox, SceneLook, PHOTO_GAP};

#[derive(Debug, Clone, Copy)]
pub struct SceneRow<'a> {
    pub words: &'a str,
    pub image_key: Option<&'a str>,
    pub shape: Option<PictureShape>,
}

fn find_wide_photo(look: &SceneLook) -> Option<PhotoBox> {
    look.photo.filter(|_| look.cover.is_none())
}

fn move_photos(looks: &mut [SceneLook]) {
    let photos = looks.iter().filter_map(find_wide_photo);
    let Some(lowest) = photos.max_by_key(|photo| photo.place.1) else {
        return;
    };
    for look in looks {
        if find_wide_photo(look).is_none() {
            continue;
        }
        look.photo = Some(lowest);
        if let Some(row) = look.rows.first_mut() {
            row.place.1 = lowest.place.1 - PHOTO_GAP;
        }
    }
}

pub fn build_looks(rows: &[SceneRow], brand: Option<&FileBrand>) -> Vec<SceneLook> {
    let count = rows.len();
    let build = |(index, row): (usize, &SceneRow)| {
        let is_end = index > 0 && index + 1 == count;
        SceneLook::build(row.words, row.shape.as_ref(), (brand, is_end))
    };
    let mut looks: Vec<SceneLook> = rows.iter().enumerate().map(build).collect();
    let mut rest = looks.as_mut_slice();
    for same in rows.chunk_by(|one, next| one.image_key == next.image_key) {
        let (part, after) = rest.split_at_mut(same.len());
        move_photos(part);
        rest = after;
    }
    looks
}

#[cfg(test)]
#[path = "look_plan_tests.rs"]
mod tests;
