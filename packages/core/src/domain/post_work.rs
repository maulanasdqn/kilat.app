use std::collections::BTreeSet;
use std::fmt::Write;

use super::carousel::Card;
use super::moved_work::WorkPart;
use super::post::{Post, PostWords};
use super::scene::{Scene, SceneVideo};
use super::work_copy::{
    build_folder_name, build_new_name, WorkEntry, WorkSource, VIDEO_NAME, WORDS_NAME,
};

const PHOTO_NAME: &str = "photo";

fn write_posted(post: &Post, text: &mut String) {
    for row in &post.posted {
        let (place, day) = (row.place.get_name(), row.posted_at.date_naive());
        let _ = writeln!(text, "Went out on {place}: {day}");
        if let Some(link) = &row.link {
            let _ = writeln!(text, "{link}");
        }
    }
}

fn write_places(post: &Post, text: &mut String) {
    for row in &post.place_words {
        let words = post.find_place_words(row.place);
        if let Some(words) = words.filter(|words| **words != post.words) {
            let place = row.place.get_name();
            let _ = write!(text, "\nWords for {place}\n\n{}\n", words.build_text());
        }
    }
}

fn write_cards(cards: &[Card], text: &mut String) {
    for (place, card) in cards.iter().enumerate() {
        let (large, small) = (card.large.trim(), card.small.trim());
        let _ = write!(text, "\nPicture {} of the carousel\n{large}\n", place + 1);
        if !small.is_empty() {
            let _ = writeln!(text, "{small}");
        }
    }
}

fn write_parts(parts: &[WorkPart], text: &mut String) {
    for (place, part) in parts.iter().enumerate() {
        let (title, words) = (part.title.trim(), part.text.trim());
        let _ = write!(text, "\nPart {}\n{title}\n{words}\n", place + 1);
    }
}

fn write_scenes(scenes: &[Scene], text: &mut String) {
    for (place, scene) in scenes.iter().enumerate() {
        let words = scene.words.trim();
        let _ = write!(text, "\nScene {} of the video\n{words}\n", place + 1);
    }
}

fn list_keys(post: &Post, video: Option<&SceneVideo>) -> Vec<(String, String)> {
    let photo = post.product.image_key.iter();
    let mut rows: Vec<(String, String)> = photo
        .map(|key| (PHOTO_NAME.to_string(), key.clone()))
        .collect();
    let moved = post.moved.iter().flat_map(|work| &work.files).enumerate();
    rows.extend(moved.map(|(place, file)| {
        let name = if file.is_picture() {
            format!("picture {}", place + 1)
        } else {
            VIDEO_NAME.to_string()
        };
        (name, file.key.clone())
    }));
    let cards = post.carousel.iter().flat_map(|row| &row.cards).enumerate();
    rows.extend(cards.filter_map(|(place, card)| {
        let key = card.image_key.clone()?;
        Some((format!("photo of picture {}", place + 1), key))
    }));
    let scenes = video.iter().flat_map(|video| &video.scenes).enumerate();
    rows.extend(scenes.filter_map(|(place, scene)| {
        let key = scene.image_key.clone()?;
        Some((format!("photo of scene {}", place + 1), key))
    }));
    let file = video.and_then(|video| video.file.as_ref()?.key.clone());
    rows.extend(file.map(|key| (VIDEO_NAME.to_string(), key)));
    let mut used = BTreeSet::new();
    rows.retain(|(_, key)| !key.is_empty() && used.insert(key.clone()));
    rows
}

impl Post {
    pub fn has_work(&self) -> bool {
        self.words != PostWords::default()
    }

    fn write_work(&self, video: Option<&SceneVideo>) -> String {
        let mut text = format!("{}\n", self.words.build_text());
        if !self.product.title.is_empty() {
            let _ = write!(text, "\nAbout: {}\n", self.product.title);
        }
        if let (None, Some(url)) = (&self.product.image_key, &self.product.image_url) {
            let _ = writeln!(text, "Photo: {url}");
        }
        write_posted(self, &mut text);
        write_places(self, &mut text);
        write_cards(
            self.carousel.as_ref().map_or(&[], |row| &row.cards),
            &mut text,
        );
        write_parts(
            self.moved.as_ref().map_or(&[], |work| &work.parts),
            &mut text,
        );
        write_scenes(video.map_or(&[], |video| &video.scenes), &mut text);
        text
    }

    pub fn list_work(
        &self,
        video: Option<&SceneVideo>,
        used: &mut BTreeSet<String>,
    ) -> Vec<WorkEntry> {
        let name = build_folder_name(self.created_at.date_naive(), self.get_title());
        let folder = build_new_name(&name, used);
        let mut entries = vec![WorkEntry {
            name: format!("{folder}/{WORDS_NAME}"),
            source: WorkSource::Text(self.write_work(video)),
        }];
        let keys = list_keys(self, video).into_iter();
        entries.extend(keys.map(|(name, key)| WorkEntry {
            name: format!("{folder}/{name}"),
            source: WorkSource::Media { key, size: None },
        }));
        entries
    }
}

#[cfg(test)]
#[path = "post_work_tests.rs"]
mod tests;
