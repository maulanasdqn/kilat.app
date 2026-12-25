use super::*;

#[test]
fn write_words_of_scenes() {
    let words = ["Fresh beans", "Use {this} \\N now\nplease"];
    let looks = words.map(|words| (SceneLook::build(words, None, (None, false)), 40));
    let text = build_subtitles(&looks);
    let first = "0:00:00.00,0:00:40.00,Words,,0,0,0,,{\\an4\\pos(84,902)\\fs121\\b700\\c&HFFFFFF&}";
    assert!(
        text.contains(&format!("Dialogue: 0,{first}Fresh beans\n")),
        "{text}"
    );
    assert!(text.contains("0:00:40.00,0:01:20.00"));
    assert!(
        text.contains("}Use \\{this\\} \\\u{2060}N\\Nnow please\n"),
        "{text}"
    );
}
