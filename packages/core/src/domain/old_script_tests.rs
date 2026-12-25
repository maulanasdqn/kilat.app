use super::*;

#[test]
fn read_short_script() {
    let script = "# Old beans go stale\n6 weeks | Most bags are six weeks old.\n\nJust a voice.";
    let read = read_script(script);
    assert_eq!(read.title.as_deref(), Some("Old beans go stale"));
    let scenes = [
        build_scene("6 weeks", "Most bags are six weeks old."),
        build_scene("", "Just a voice."),
    ];
    assert_eq!(read.scenes, scenes);
    assert_eq!(read.description, "");
}

#[test]
fn read_long_script() {
    let script = "# Why beans go stale\n\n## Day one\nMonday | We roast.\n\n## Description\n\n\
        Why beans go stale\n\nChapters\n0:00 Day one";
    let read = read_script(script);
    let scenes = [
        build_scene("Day one", ""),
        build_scene("Monday", "We roast."),
    ];
    assert_eq!(read.scenes, scenes);
    assert_eq!(read.description, "Chapters\n0:00 Day one");
}
