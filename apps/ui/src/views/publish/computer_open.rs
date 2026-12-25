use dioxus::prelude::*;
use serde::Deserialize;
use serde::Serialize;

const COPY_SCRIPT: &str = include_str!("../../copy.js");
const OPEN_SCRIPT: &str = "const answer = copyText(text); saveAll(files); \
    const tab = window.open(address, '_blank'); if (tab) tab.opener = null; \
    return { is_open: Boolean(tab), is_copied: await answer };";
const END_SCRIPT: &str = "const load = async (path) => { \
    const answer = await fetch(path, { method: 'HEAD' }).catch(() => null); \
    const type = (answer?.ok && answer.headers.get('content-type')) || ''; \
    const end = type.split(';')[0].split('/')[1] || ''; \
    return end.replace('jpeg', 'jpg').replace(/[^a-z0-9]/g, ''); }; \
    return await Promise.all(paths.map(load));";

pub type NamedFile = (String, String);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedSite {
    pub is_open: bool,
    pub is_copied: bool,
}

fn format_values(values: &impl Serialize) -> String {
    serde_json::to_string(values).unwrap_or_default()
}

pub async fn open_site(text: &str, files: &[NamedFile], address: &str) -> OpenedSite {
    let values = format_values(&(text, files, address));
    let script = format!("{COPY_SCRIPT} const [text, files, address] = {values}; {OPEN_SCRIPT}");
    let answer = document::eval(&script).join::<OpenedSite>().await;
    answer.unwrap_or_default()
}

pub async fn copy_words(text: &str) -> bool {
    let text = format_values(&text);
    let script = format!("{COPY_SCRIPT} return await copyText({text});");
    let answer = document::eval(&script).join::<bool>().await;
    answer.unwrap_or_default()
}

pub fn save_named_files(files: &[NamedFile]) {
    let files = format_values(&files);
    let _ = document::eval(&format!("{COPY_SCRIPT} await saveAll({files});"));
}

pub async fn load_file_ends(paths: &[String]) -> Vec<String> {
    let paths = format_values(&paths);
    let script = format!("const paths = {paths}; {END_SCRIPT}");
    let ends = document::eval(&script).join::<Vec<String>>().await;
    ends.unwrap_or_default()
}

pub async fn has_mouse() -> bool {
    let script = "return matchMedia('(hover: hover) and (pointer: fine)').matches;";
    let answer = document::eval(script).join::<bool>().await;
    answer.unwrap_or_default()
}
