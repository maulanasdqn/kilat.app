use super::*;

#[test]
fn find_answer_with_zone() {
    let path = add_zone("/plan?week=0", "Asia/Tokyo");
    assert_eq!(path, "/plan?week=0&time_zone=Asia/Tokyo");
    assert_eq!(add_zone("/plan", "UTC"), "/plan?time_zone=UTC");
    let rows = vec![(path, "[1]".to_string())];
    let answers = EarlyAnswers { rows };
    let find = |path| answers.find_start::<Vec<u8>>(&add_zone(path, ""));
    assert_eq!(find("/plan?week=0"), Some(vec![1]));
    assert_eq!(find("/plan?week=1"), None);
}

#[test]
fn find_answer_by_path() {
    let rows = vec![("/countries".to_string(), "[1,2]".to_string())];
    let answers = EarlyAnswers { rows };
    assert_eq!(answers.find::<Vec<u8>>("/countries"), Some(vec![1, 2]));
    assert_eq!(answers.find::<Vec<u8>>("/countries?page=2"), None);
    assert_eq!(answers.find::<String>("/countries"), None);
}
