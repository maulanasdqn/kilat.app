use super::*;

#[test]
fn write_words_of_scenes() {
    let scenes = ["Fresh beans", "Use {this} \\N now\nplease"].map(|words| {
        let mut scene = Scene::build(words, None);
        scene.words = words.to_string();
        scene.seconds = 40;
        scene
    });
    let text = build_subtitles(scenes.iter());
    assert!(text.contains("Dialogue: 0,0:00:00.00,0:00:40.00,Words,,0,0,0,,Fresh beans\n"));
    let second = "0:00:40.00,0:01:20.00,Words,,0,0,0,,Use \\{this\\} \\\u{2060}N now please\n";
    assert!(text.contains(second));
}
