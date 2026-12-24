use super::*;

fn build_file(state: FileState) -> VideoFile {
    VideoFile {
        id: "a".to_string(),
        state,
        is_current: state == FileState::Ready,
        has_file: false,
        problem: None,
        seconds_left: Some(130),
        can_mail: true,
        words: FileWords::Same,
    }
}

#[test]
fn show_file_action() {
    let rows = [
        (FileState::Waiting, FileAction::Wait),
        (FileState::Running, FileAction::Wait),
        (FileState::Ready, FileAction::Watch),
        (FileState::Failed, FileAction::Make),
    ];
    for (state, wanted) in rows {
        assert_eq!(find_file_action(Some(&build_file(state))), wanted);
    }
    assert_eq!(find_file_action(None), FileAction::Make);
    let mut old = build_file(FileState::Ready);
    old.is_current = false;
    assert_eq!(find_file_action(Some(&old)), FileAction::Make);
}

#[test]
fn show_time_left() {
    let mut file = build_file(FileState::Running);
    let line = "About 3 minutes left. You can close kilat, and we send you an email";
    assert_eq!(format_wait(&file), line);
    file.can_mail = false;
    file.seconds_left = Some(9);
    let line = "Less than a minute left. You can close kilat. Your video waits on Home";
    assert_eq!(format_wait(&file), line);
    assert_eq!(list_steps(FileState::Waiting)[1].1, "Next");
    assert_eq!(list_steps(FileState::Running)[1].1, "Now");
}

#[test]
fn find_choice_before_sending() {
    let mut file = build_file(FileState::Ready);
    file.has_file = true;
    assert_eq!(find_video_choice(&file), None);
    assert_eq!(format_video_link(Some(&file)), "Watch my video");
    file.words = FileWords::Old;
    let choice = find_video_choice(&file).expect("The page has no choice.");
    assert_eq!(choice.send_label, "Send it like this");
    file.state = FileState::Running;
    let choice = find_video_choice(&file).expect("The page has no choice.");
    assert!(choice.has_new_file && choice.send_label == "Send the old video");
    file.has_file = false;
    file.state = FileState::Failed;
    let choice = find_video_choice(&file).expect("The page has no choice.");
    assert_eq!(choice.send_label, "Send the photo");
    assert_eq!(format_video_link(Some(&file)), "Make a video");
    assert_eq!(format_video_link(None), "Make a video");
}
