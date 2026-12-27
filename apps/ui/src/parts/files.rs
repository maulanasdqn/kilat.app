use dioxus::prelude::*;
use serde::Deserialize;

use crate::parts::Part;

const LOAD_SCRIPT: &str = include_str!("load_file.js");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadTurn {
    Wanted,
    Early,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileState {
    Here,
    Old,
    Silent,
}

pub fn build_load_script(part: Part, turn: LoadTurn) -> String {
    let (name, is_wanted) = (part.get_name(), turn == LoadTurn::Wanted);
    format!("const name = '{name}', isWanted = {is_wanted}; {LOAD_SCRIPT}")
}

pub async fn load_file(part: Part, turn: LoadTurn) -> FileState {
    let script = build_load_script(part, turn);
    let answer = document::eval(&script).join::<FileState>().await;
    answer.unwrap_or(FileState::Here)
}

#[cfg(feature = "server")]
mod list {
    use std::path::PathBuf;
    use std::sync::LazyLock;
    use std::time::SystemTime;

    use dioxus::prelude::*;
    use document::LinkProps;
    use document::MetaProps;

    use crate::parts::Part;

    const MAIN_START: &str = "kilat-ui_bg-";
    const PROGRAM_END: &str = ".wasm";

    pub static FILES: LazyLock<Vec<String>> = LazyLock::new(load_file_names);

    fn find_folder() -> Option<PathBuf> {
        if let Ok(path) = std::env::var("DIOXUS_PUBLIC_PATH") {
            return Some(PathBuf::from(path).join("assets"));
        }
        let program = std::env::current_exe().ok()?;
        Some(program.parent()?.join("public").join("assets"))
    }

    pub fn sort_newest(rows: impl Iterator<Item = (Option<SystemTime>, String)>) -> Vec<String> {
        let mut rows: Vec<_> = rows.collect();
        rows.sort_by(|(first, _), (second, _)| second.cmp(first));
        rows.into_iter().map(|(_, name)| name).collect()
    }

    fn load_file_names() -> Vec<String> {
        let rows = find_folder().and_then(|folder| std::fs::read_dir(folder).ok());
        let rows = rows.into_iter().flatten().flatten();
        let rows = rows.filter_map(|row| {
            let saved_at = row.metadata().and_then(|facts| facts.modified()).ok();
            Some((saved_at, row.file_name().into_string().ok()?))
        });
        sort_newest(rows.filter(|(_, name)| name.ends_with(PROGRAM_END)))
    }

    pub fn find_part_file(files: &[String], part: Part) -> Option<String> {
        let wanted = format!("_{}-", part.get_name());
        let mut files = files.iter();
        let file = files.find(|file| file.starts_with("module_") && file.contains(&wanted))?;
        Some(format!("/assets/{file}"))
    }

    pub fn build_file_list(files: &[String]) -> String {
        let rows = Part::ALL.into_iter().filter_map(|part| {
            let file = find_part_file(files, part)?;
            Some(format!("{}={file}", part.get_name()))
        });
        rows.collect::<Vec<_>>().join(" ")
    }

    pub fn find_main_file(files: &[String]) -> Option<String> {
        let file = files.iter().find(|file| file.starts_with(MAIN_START))?;
        Some(format!("/assets/{file}"))
    }

    pub fn send_fact(name: &str, content: String) {
        let facts = MetaProps::builder().name(name.to_string());
        document::document().create_meta(facts.content(content).build());
    }

    pub fn send_early_file(file: Option<String>) {
        let Some(file) = file else { return };
        let link = LinkProps::builder().rel("preload".to_string());
        let link = link.r#as("fetch".to_string()).href(file);
        let link = link.crossorigin("anonymous".to_string());
        document::document().create_link(link.build());
    }
}

#[cfg(feature = "server")]
pub fn send_part_facts(part: Part) {
    use list::find_part_file;
    use list::send_early_file;
    use list::send_fact;
    use list::FILES;

    send_fact("kilat-part", part.get_name().to_string());
    send_early_file(find_part_file(&FILES, part));
}

#[cfg(not(feature = "server"))]
pub fn send_part_facts(_part: Part) {}

#[cfg(feature = "server")]
fn send_file_list() {
    use list::build_file_list;
    use list::find_main_file;
    use list::send_early_file;
    use list::send_fact;
    use list::FILES;

    send_early_file(find_main_file(&FILES));
    send_fact("kilat-parts", build_file_list(&FILES));
}

#[cfg(not(feature = "server"))]
fn send_file_list() {}

#[component]
pub fn ShowPartFiles() -> Element {
    use_hook(send_file_list);
    rsx! {}
}

#[cfg(all(test, feature = "server"))]
#[path = "file_tests.rs"]
mod tests;
