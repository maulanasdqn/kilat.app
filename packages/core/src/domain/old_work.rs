use std::collections::BTreeSet;
use std::collections::HashMap;
use std::fmt::Write;

use super::moved_work::WorkFile;
use super::old_account::OldWorkspace;
use super::old_draft::OldDraft;
use super::work_copy::{build_folder_name, build_new_name, WorkEntry, WorkSource};

const WORDS_NAME: &str = "words.txt";
const ARCHIVE_NAME: &str = "Archive/";

pub type SizedFiles = HashMap<String, (WorkFile, u64)>;

fn write_words(draft: &OldDraft, files: &SizedFiles) -> String {
    let mut text = format!("{}\n", draft.title.trim());
    let body = draft.text.trim();
    if !body.is_empty() {
        let _ = write!(text, "\n{body}\n");
    }
    for (place, slide) in draft.slides.iter().enumerate() {
        let (title, words) = (slide.title.trim(), slide.text.trim());
        let _ = write!(text, "\nSlide {}\n{title}\n{words}\n", place + 1);
    }
    for (place, key) in draft.files.iter().enumerate() {
        if !files.contains_key(key) {
            let number = place + 1;
            let _ = write!(
                text,
                "\nPhoto or clip {number} is missing. We did not find it in Zonehook\n"
            );
        }
    }
    text
}

fn list_files(draft: &OldDraft, files: &SizedFiles) -> Vec<WorkEntry> {
    let keys = draft.files.iter().enumerate();
    let found = keys.filter_map(|(place, key)| Some((place, files.get(key)?)));
    let rows = found.map(|(place, (file, size))| WorkEntry {
        name: format!("{} {}", place + 1, file.name),
        source: WorkSource::Media {
            key: file.key.clone(),
            size: *size,
        },
    });
    rows.collect()
}

impl OldWorkspace {
    pub fn list_work(&self, files: &SizedFiles) -> Vec<WorkEntry> {
        let mut used = BTreeSet::new();
        let mut entries = Vec::new();
        let drafts = self.drafts.iter().map(|draft| ("", draft));
        let archive = self.archive.iter().map(|draft| (ARCHIVE_NAME, draft));
        for (start, draft) in drafts.chain(archive) {
            let title = format!("{} {}", draft.kind.get_name(), draft.title);
            let name = build_folder_name(draft.created_at.date_naive(), &title);
            let folder = build_new_name(&format!("{start}{name}"), &mut used);
            let words = WorkEntry {
                name: WORDS_NAME.to_string(),
                source: WorkSource::Text(write_words(draft, files)),
            };
            let rows = std::iter::once(words).chain(list_files(draft, files));
            entries.extend(rows.map(|entry| WorkEntry {
                name: format!("{folder}/{}", entry.name),
                ..entry
            }));
        }
        entries
    }
}

#[cfg(test)]
#[path = "old_work_tests.rs"]
mod tests;
