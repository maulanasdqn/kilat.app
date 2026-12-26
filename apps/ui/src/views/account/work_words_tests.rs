use super::*;

const SIZE: WorkSize = WorkSize {
    posts: 24,
    pictures: 31,
    videos: 0,
    carousels: 1,
    bytes: 180 * 1024 * 1024,
    can_mail: true,
};

#[test]
fn hide_empty_rows() {
    let rows = [("Posts, with the words", 24), ("Pictures", 31)];
    assert_eq!(list_work_rows(&SIZE), rows);
}

#[test]
fn write_work_lines() {
    let line = "Get all posts of Northbeam in one file, with a folder for each post";
    assert_eq!(format_work_line("Northbeam"), line);
    assert!(format_work_line(" ").starts_with("Get all your posts"));
    let line = "About 180 MB. It opens on each computer";
    assert_eq!(format_size_line(SIZE.bytes), line);
    assert!(format_size_line(900).starts_with("Less than 1 MB."));
}
