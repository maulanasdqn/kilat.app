use dioxus::prelude::*;
use serde::Deserialize;

use crate::parts::Part;

const LOAD_SCRIPT: &str = include_str!("load_file.js");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileState {
    Here,
    Old,
    Silent,
}

pub async fn load_file(part: Part) -> FileState {
    let name = part.get_name();
    let script = format!("const name = '{name}'; {LOAD_SCRIPT}");
    let answer = document::eval(&script).join::<FileState>().await;
    answer.unwrap_or(FileState::Here)
}

#[cfg(feature = "server")]
mod list {
    use std::path::PathBuf;
    use std::sync::LazyLock;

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

    fn load_file_names() -> Vec<String> {
        let rows = find_folder().and_then(|folder| std::fs::read_dir(folder).ok());
        let names = rows.into_iter().flatten().flatten();
        let names = names.filter_map(|row| row.file_name().into_string().ok());
        names.filter(|name| name.ends_with(PROGRAM_END)).collect()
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
