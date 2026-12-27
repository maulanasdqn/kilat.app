use std::time::Duration;
use std::time::SystemTime;

use crate::parts::files::list::build_file_list;
use crate::parts::files::list::find_main_file;
use crate::parts::files::list::find_part_file;
use crate::parts::files::list::sort_newest;
use crate::parts::Part;

fn build_time(seconds: u64) -> Option<SystemTime> {
    SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
}

#[test]
fn find_newest_file() {
    let rows = [
        (build_time(5), "kilat-ui_bg-dxh1.wasm".to_string()),
        (build_time(9), "kilat-ui_bg-dxh2.wasm".to_string()),
        (None, "kilat-ui_bg-dxh3.wasm".to_string()),
    ];
    let files = sort_newest(rows.into_iter());
    let main = find_main_file(&files);
    assert_eq!(main.as_deref(), Some("/assets/kilat-ui_bg-dxh2.wasm"));
}

fn build_files() -> Vec<String> {
    let names = [
        "chunk_0_split-dxh1.wasm",
        "kilat-ui_bg-dxh2.wasm",
        "module_0_discover-dxh3.wasm",
        "module_3_posts-dxh4.wasm",
    ];
    names.map(String::from).to_vec()
}

#[test]
fn find_part_files() {
    let files = build_files();
    let found = find_part_file(&files, Part::Posts);
    assert_eq!(found.as_deref(), Some("/assets/module_3_posts-dxh4.wasm"));
    assert_eq!(find_part_file(&files, Part::Settings), None);
    let main = find_main_file(&files);
    assert_eq!(main.as_deref(), Some("/assets/kilat-ui_bg-dxh2.wasm"));
}

#[test]
fn list_part_files() {
    let list = build_file_list(&build_files());
    let wanted =
        "discover=/assets/module_0_discover-dxh3.wasm posts=/assets/module_3_posts-dxh4.wasm";
    assert_eq!(list, wanted);
    assert_eq!(build_file_list(&[]), "");
}
