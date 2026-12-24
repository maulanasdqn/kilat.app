use super::*;

#[test]
fn find_answer_by_path() {
    let rows = vec![("/countries".to_string(), "[1,2]".to_string())];
    let answers = EarlyAnswers { rows };
    assert_eq!(answers.find::<Vec<u8>>("/countries"), Some(vec![1, 2]));
    assert_eq!(answers.find::<Vec<u8>>("/countries?page=2"), None);
    assert_eq!(answers.find::<String>("/countries"), None);
}
