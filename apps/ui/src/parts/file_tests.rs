use crate::parts::files::list::build_file_list;
use crate::parts::files::list::find_main_file;
use crate::parts::files::list::find_part_file;
use crate::parts::Part;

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
